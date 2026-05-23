// Texture generator: converts a heightmap into tiled GPU textures,
// using a gradient LUT and background parallel processing.
use crate::state::{Gradient, GradientLut, HeightMap};

use std::collections::hash_map::{DefaultHasher, HashMap};
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex};

use crossbeam_channel::Receiver;
use egui::{ColorImage, TextureHandle, TextureOptions, Ui};
use rayon::iter::{IntoParallelIterator, ParallelIterator};

type TileIndex = (usize, usize);

#[derive(Clone)]
struct InFlightJob {
    rx: Receiver<TileIndex>,
    images: Arc<Mutex<Vec<Option<ColorImage>>>>,
}

// Main texture cache + async generation state.
// Stores both completed textures and in-progress jobs.
#[derive(Clone)]
pub struct HeightMapTexture {
    pub max_tile_x: usize,
    pub max_tile_y: usize,

    pub local_min: f64,
    pub local_max: f64,

    source_height_map: HeightMap,

    // Cached final GPU textures (keyed by gradient + min/max)
    cached_tiles: HashMap<u64, Vec<Option<TextureHandle>>>,

    // Active background generation tasks
    in_flight_jobs: HashMap<u64, InFlightJob>,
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
            cached_tiles: HashMap::new(),
            in_flight_jobs: HashMap::new(),
        }
    }

    // Spawns a background worker that rasterizes the heightmap into tiles.
    // Each tile is computed in parallel and sent back via channel.
    fn spawn_worker(&self, lut: GradientLut<256>, min_max: (f64, f64)) -> InFlightJob {
        let (tx, rx) = crossbeam_channel::unbounded();
        let height_map = self.source_height_map.clone();
        let max_tile_x = self.max_tile_x;
        let max_tile_y = self.max_tile_y;

        let images = Arc::new(Mutex::new(vec![None; max_tile_x * max_tile_y]));
        let worker_images = images.clone();

        std::thread::spawn(move || {
            let image_height = height_map.height;
            let image_width = height_map.width;

            // Precompute normalization factor for height values
            let inv_range = 1.0 / (min_max.1 - min_max.0).max(1e-10);

            let total_tiles = max_tile_x * max_tile_y;

            // Each tile is processed independently in parallel
            (0..total_tiles)
                .into_par_iter()
                .for_each_with(tx, |tx, idx| {
                    // Computes tile position and size
                    let tile_y = idx / max_tile_x;
                    let tile_x = idx % max_tile_x;
                    let base_y = tile_y * HeightMapTexture::MAX_TEXTURE_SIDE;
                    let base_x = tile_x * HeightMapTexture::MAX_TEXTURE_SIDE;
                    let tile_height =
                        (image_height - base_y).min(HeightMapTexture::MAX_TEXTURE_SIDE);
                    let tile_width = (image_width - base_x).min(HeightMapTexture::MAX_TEXTURE_SIDE);

                    // Final pixel buffer for this tile (RGBA8)
                    let mut pixels = vec![0u8; tile_width * tile_height * 4];

                    let mut row_idx = base_y * image_width;

                    // Rasterize height values into colors
                    for row in 0..tile_height {
                        let base = row_idx + base_x;

                        for col in 0..tile_width {
                            let depth = height_map.data[base + col];

                            // Normalize height into [0,1]
                            let t = ((depth - min_max.0) * inv_range).clamp(0.0, 1.0);

                            // Map to LUT index
                            let lut_idx = ((t * 255.0) as usize).min(255);
                            let rgba = lut.data[lut_idx];

                            let i = (row * tile_width + col) * 4;
                            pixels[i..i + 4].copy_from_slice(&rgba);
                        }
                        row_idx += image_width;
                    }

                    let image =
                        ColorImage::from_rgba_unmultiplied([tile_width, tile_height], &pixels);

                    let tile_index = tile_y * max_tile_x + tile_x;

                    worker_images.lock().unwrap()[tile_index] = Some(image);

                    let _ = tx.send((tile_x, tile_y));
                });
        });

        InFlightJob { rx, images }
    }

    // Returns cached textures if available, otherwise starts async generation.
    pub fn get(
        &mut self,
        ui: &mut Ui,
        gradient: Gradient,
        global_min_max: Option<(f64, f64)>,
    ) -> Option<&Vec<Option<TextureHandle>>> {
        let min_max = global_min_max.unwrap_or((self.local_min, self.local_max));

        // Build stable cache key from gradient + normalization range
        let round = |v: f64| (v * 1_000_000.0).round() as i64;

        // Computes texture hash
        let mut hasher = DefaultHasher::new();
        gradient.hash(&mut hasher);
        round(min_max.0).hash(&mut hasher);
        round(min_max.1).hash(&mut hasher);
        let cache_key = hasher.finish();

        // Fast path: already fully computed
        if self.cached_tiles.contains_key(&cache_key)
            && !self.in_flight_jobs.contains_key(&cache_key)
        {
            return self.cached_tiles.get(&cache_key);
        }

        // Start background generation if not already running
        if !self.in_flight_jobs.contains_key(&cache_key) {
            let job = self.spawn_worker(gradient.lut::<256>(), min_max);
            let textures = vec![None; self.max_tile_x * self.max_tile_y];
            self.cached_tiles.insert(cache_key, textures);
            self.in_flight_jobs.insert(cache_key, job);
        }

        // Drain completed tiles from worker
        if let Some(job) = self.in_flight_jobs.get(&cache_key) {
            let textures = self.cached_tiles.get_mut(&cache_key).unwrap();

            for (tile_x, tile_y) in job.rx.try_iter() {
                let tile_index = tile_y * self.max_tile_x + tile_x;

                let image = {
                    let mut images = job.images.lock().unwrap();
                    images[tile_index].take().unwrap()
                };

                let id = format!(
                    "hmt_{}_{}_{}_{}",
                    cache_key,
                    tile_x,
                    tile_y,
                    Self::MAX_TEXTURE_SIDE
                );

                let handle = ui.ctx().load_texture(&id, image, TextureOptions::LINEAR);

                textures[tile_index] = Some(handle);
            }

            // Check if all tiles are ready
            if textures.iter().all(|t| t.is_some()) {
                self.in_flight_jobs.remove(&cache_key);
                return self.cached_tiles.get(&cache_key);
            }
        }

        None
    }
}
