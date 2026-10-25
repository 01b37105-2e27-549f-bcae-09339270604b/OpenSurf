// Texture generator: converts a surface into tiled GPU textures,
// using a gradient LUT and background parallel processing.
use crate::state::surface::SurfaceSnapshot;
use crate::state::{ColorMap, Gradient, GradientLut};

use std::collections::hash_map::{DefaultHasher, HashMap};
use std::hash::{Hash, Hasher};
use std::sync::atomic::Ordering;
use std::sync::{Arc, OnceLock, atomic::AtomicUsize};

use egui::{ColorImage, TextureHandle, TextureOptions, Ui};
use rayon::iter::{IntoParallelIterator, ParallelIterator};

// Shared state between worker and UI holding per-tile write-once images and
// an atomic counter used to detect completion of the full generation batch.
struct GenerationState {
    images: Arc<[OnceLock<ColorImage>]>,
    remaining_tiles: Arc<AtomicUsize>,
}

// Cache entry for a single texture configuration (gradient + min/max range),
// storing GPU texture handles and an optional active generation state.
struct TextureCacheEntry {
    textures: Vec<Option<TextureHandle>>,
    generation: Option<GenerationState>,
}

// Main cache and coordinator for tiled surface textures, owning source data,
// cached GPU textures, and active background generation jobs.
pub struct SurfaceTexture {
    texture_cache: HashMap<u64, TextureCacheEntry>,
}

impl SurfaceTexture {
    pub const MAX_TEXTURE_SIDE: usize = 256;

    pub fn new() -> Self {
        Self {
            texture_cache: HashMap::new(),
        }
    }

    pub fn tiled(surface: &SurfaceSnapshot) -> (usize, usize) {
        (
            surface.width.div_ceil(Self::MAX_TEXTURE_SIDE),
            surface.height.div_ceil(Self::MAX_TEXTURE_SIDE),
        )
    }

    // Spawns a background thread that rasterizes the Surface into tiles using
    // rayon. Each tile is computed independently and written once into a OnceLock,
    // while progress is tracked via an atomic counter.
    fn start_texture_generation(
        &self,
        surface: Arc<SurfaceSnapshot>,
        lut: GradientLut<256>,
        color_map: ColorMap,
        min_max: (f32, f32),
    ) -> GenerationState {
        let max_tiles = Self::tiled(&surface);
        let total_tiles = max_tiles.0 * max_tiles.1;
        let max_pixels = Self::MAX_TEXTURE_SIDE * Self::MAX_TEXTURE_SIDE * 4;

        let images: Arc<[OnceLock<ColorImage>]> =
            (0..total_tiles).map(|_| OnceLock::new()).collect();
        let remaining_tiles = Arc::new(AtomicUsize::new(total_tiles));

        let worker_images = images.clone();
        let worker_remaining_tiles = remaining_tiles.clone();

        std::thread::spawn(move || {
            let norm_factor = 1.0 / (min_max.1 - min_max.0).max(1e-10);

            (0..total_tiles)
                .into_par_iter()
                .map_init(
                    || vec![0u8; max_pixels],
                    |pixels, idx| {
                        let tile_y = idx / max_tiles.0;
                        let tile_x = idx % max_tiles.0;

                        let base_y = tile_y * SurfaceTexture::MAX_TEXTURE_SIDE;
                        let base_x = tile_x * SurfaceTexture::MAX_TEXTURE_SIDE;

                        let tile_height = surface
                            .height
                            .saturating_sub(base_y)
                            .min(SurfaceTexture::MAX_TEXTURE_SIDE);
                        let tile_width = surface
                            .width
                            .saturating_sub(base_x)
                            .min(SurfaceTexture::MAX_TEXTURE_SIDE);
                        let used_len = tile_width * tile_height * 4;

                        for row in 0..tile_height {
                            for col in 0..tile_width {
                                let world_y = base_y + row;
                                let world_x = base_x + col;

                                let depth = surface.value(world_x, world_y);
                                let mapped = color_map.map(depth, min_max);
                                let lut_idx = (mapped * 255.0).round() as usize;
                                let rgba = lut.data[lut_idx];

                                let i = (row * tile_width + col) * 4;

                                pixels[i] = rgba[0];
                                pixels[i + 1] = rgba[1];
                                pixels[i + 2] = rgba[2];
                                pixels[i + 3] = rgba[3];
                            }
                        }

                        let image = ColorImage::from_rgba_unmultiplied(
                            [tile_width, tile_height],
                            &pixels[..used_len],
                        );

                        worker_images[idx]
                            .set(image)
                            .expect("Expect tile to be generated only once");
                        worker_remaining_tiles.fetch_sub(1, Ordering::AcqRel);
                    },
                )
                .for_each(|_| {});
        });

        GenerationState {
            images,
            remaining_tiles,
        }
    }

    // Frame-driven cache resolver that starts generation if needed, uploads ready
    // tiles to the GPU, and progressively fills the texture cache until complete.
    pub fn get_or_update(
        &mut self,
        ui: &mut Ui,
        surface: Arc<SurfaceSnapshot>,
        gradient: Gradient,
        color_map: ColorMap,
        global_min_max: Option<(f32, f32)>,
    ) -> &[Option<TextureHandle>] {
        let min_max = global_min_max.unwrap_or((surface.min, surface.max));
        let round = |v: f32| (v * 1_000_000.0).round() as i64;

        let mut hasher = DefaultHasher::new();
        gradient.hash(&mut hasher);
        color_map.hash(&mut hasher);
        surface.key.hash(&mut hasher);
        round(min_max.0).hash(&mut hasher);
        round(min_max.1).hash(&mut hasher);
        let cache_key = hasher.finish();

        if !self.texture_cache.contains_key(&cache_key) {
            let generation =
                self.start_texture_generation(surface, gradient.lut::<256>(), color_map, min_max);

            self.texture_cache.insert(
                cache_key,
                TextureCacheEntry {
                    textures: vec![None; generation.images.len()],
                    generation: Some(generation),
                },
            );
        }

        let entry = self
            .texture_cache
            .get_mut(&cache_key)
            .expect("cache key must exist after insert");

        if entry.generation.is_none() {
            return &entry.textures;
        }

        if let Some(generating) = &entry.generation {
            let total = entry.textures.len();

            for idx in 0..total {
                if entry.textures[idx].is_some() {
                    continue;
                }

                if let Some(image) = generating.images[idx].get() {
                    let id = format!("SurfTx_{}_{}_{}", cache_key, idx, Self::MAX_TEXTURE_SIDE);

                    let handle = ui
                        .ctx()
                        .load_texture(id, image.clone(), TextureOptions::LINEAR);

                    entry.textures[idx] = Some(handle);
                }
            }

            let done = generating.remaining_tiles.load(Ordering::Acquire) == 0
                && entry.textures.iter().all(|t| t.is_some());

            if done {
                entry.generation = None;
            }
        }

        &entry.textures
    }
}
