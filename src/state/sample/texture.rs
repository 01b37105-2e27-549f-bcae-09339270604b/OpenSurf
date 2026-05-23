// Texture generator: converts a heightmap into tiled GPU textures,
// using a gradient LUT and background parallel processing.
use crate::state::{Gradient, GradientLut, HeightMap};

use std::collections::hash_map::{DefaultHasher, HashMap};
use std::hash::{Hash, Hasher};
use std::sync::atomic::Ordering;
use std::sync::{Arc, OnceLock, atomic::AtomicUsize};

use egui::{ColorImage, TextureHandle, TextureOptions, Ui};
use rayon::iter::{IntoParallelIterator, ParallelIterator};

// Shared state between worker and UI holding per-tile write-once images and
// an atomic counter used to detect completion of the full generation batch.
struct GenerationState {
    images: Arc<Vec<OnceLock<ColorImage>>>,
    remaining_tiles: Arc<AtomicUsize>,
}

// Cache entry for a single texture configuration (gradient + min/max range),
// storing GPU texture handles and an optional active generation state.
struct TextureCacheEntry {
    textures: Vec<Option<TextureHandle>>,
    generation: Option<GenerationState>,
}

// Main cache and coordinator for tiled heightmap textures, owning source data,
// cached GPU textures, and active background generation jobs.
pub struct HeightMapTexture {
    pub max_tile_x: usize,
    pub max_tile_y: usize,

    pub local_min: f64,
    pub local_max: f64,

    source_height_map: HeightMap,
    texture_cache: HashMap<u64, TextureCacheEntry>,
}

impl HeightMapTexture {
    pub const MAX_TEXTURE_SIDE: usize = 256;

    // Builds tile grid dimensions and computes min/max of the dataset
    pub fn from_height_map(height_map: HeightMap) -> Self {
        Self {
            max_tile_x: height_map.width.div_ceil(Self::MAX_TEXTURE_SIDE),
            max_tile_y: height_map.height.div_ceil(Self::MAX_TEXTURE_SIDE),

            local_min: height_map.data.iter().fold(f64::INFINITY, |a, b| a.min(*b)),
            local_max: height_map
                .data
                .iter()
                .fold(f64::NEG_INFINITY, |a, b| a.max(*b)),

            source_height_map: height_map,
            texture_cache: HashMap::new(),
        }
    }

    // Spawns a background thread that rasterizes the heightmap into tiles using
    // rayon; each tile is computed independently and written once into a OnceLock,
    // while progress is tracked via an atomic counter.
    fn start_texture_generation(
        &self,
        lut: GradientLut<256>,
        min_max: (f64, f64),
    ) -> GenerationState {
        let max_tile_x = self.max_tile_x;
        let max_tile_y = self.max_tile_y;
        let height_map = self.source_height_map.clone();

        let total_tiles = max_tile_x * max_tile_y;
        let images = Arc::new(
            (0..total_tiles)
                .map(|_| OnceLock::new())
                .collect::<Vec<_>>(),
        );
        let remaining_tiles = Arc::new(AtomicUsize::new(total_tiles));
        let worker_images = images.clone();
        let worker_remaining_tiles = remaining_tiles.clone();

        std::thread::spawn(move || {
            let image_height = height_map.height;
            let image_width = height_map.width;

            let norm_factor = 1.0 / (min_max.1 - min_max.0).max(1e-10);

            (0..total_tiles).into_par_iter().for_each(|idx| {
                let tile_y = idx / max_tile_x;
                let tile_x = idx % max_tile_x;

                let base_y = tile_y * HeightMapTexture::MAX_TEXTURE_SIDE;
                let base_x = tile_x * HeightMapTexture::MAX_TEXTURE_SIDE;

                let tile_height = (image_height - base_y).min(HeightMapTexture::MAX_TEXTURE_SIDE);
                let tile_width = (image_width - base_x).min(HeightMapTexture::MAX_TEXTURE_SIDE);

                let mut pixels = vec![0u8; tile_width * tile_height * 4];

                let mut row_idx = base_y * image_width;

                for row in 0..tile_height {
                    let base = row_idx + base_x;

                    for col in 0..tile_width {
                        let depth = height_map.data[base + col];

                        let t = ((depth - min_max.0) * norm_factor).clamp(0.0, 1.0);

                        let lut_idx = ((t * 255.0) as usize).min(255);
                        let rgba = lut.data[lut_idx];

                        let i = (row * tile_width + col) * 4;
                        pixels[i..i + 4].copy_from_slice(&rgba);
                    }
                    row_idx += image_width;
                }

                let image = ColorImage::from_rgba_unmultiplied([tile_width, tile_height], &pixels);

                let _ = worker_images[idx].set(image);
                worker_remaining_tiles.fetch_sub(1, Ordering::AcqRel);
            });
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
        gradient: Gradient,
        global_min_max: Option<(f64, f64)>,
    ) -> Option<&Vec<Option<TextureHandle>>> {
        let min_max = global_min_max.unwrap_or((self.local_min, self.local_max));

        let round = |v: f64| (v * 1_000_000.0).round() as i64;

        let mut hasher = DefaultHasher::new();
        gradient.hash(&mut hasher);
        round(min_max.0).hash(&mut hasher);
        round(min_max.1).hash(&mut hasher);
        let cache_key = hasher.finish();

        if !self.texture_cache.contains_key(&cache_key) {
            let generation = self.start_texture_generation(gradient.lut::<256>(), min_max);

            self.texture_cache.insert(
                cache_key,
                TextureCacheEntry {
                    textures: vec![None; self.max_tile_x * self.max_tile_y],
                    generation: Some(generation),
                },
            );
        }

        let entry = self.texture_cache.get_mut(&cache_key).unwrap();

        if entry.generation.is_none() {
            return Some(&entry.textures);
        }

        if let Some(generating) = &entry.generation {
            let total = entry.textures.len();

            for idx in 0..total {
                if entry.textures[idx].is_some() {
                    continue;
                }

                if let Some(image) = generating.images[idx].get() {
                    let tile_x = idx % self.max_tile_x;
                    let tile_y = idx / self.max_tile_x;

                    let id = format!(
                        "hmt_{}_{}_{}_{}",
                        cache_key,
                        tile_x,
                        tile_y,
                        Self::MAX_TEXTURE_SIDE
                    );

                    let handle = ui
                        .ctx()
                        .load_texture(id, image.clone(), TextureOptions::LINEAR);

                    entry.textures[idx] = Some(handle);
                }
            }

            let done = generating.remaining_tiles.load(Ordering::Acquire) == 0;

            if done {
                entry.generation = None;
            }
        }

        Some(&entry.textures)
    }
}
