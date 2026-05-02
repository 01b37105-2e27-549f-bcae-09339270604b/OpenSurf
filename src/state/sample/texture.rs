use crate::state::app::data::HeightMapGradient;
use crate::state::height_map::HeightMap;

use std::collections::hash_map::{DefaultHasher, HashMap};
use std::hash::{Hash, Hasher};
use std::thread::spawn;

use crossbeam_channel::{Receiver, unbounded};
use egui::{ColorImage, TextureHandle, TextureOptions, Ui};
use rayon::iter::{IntoParallelIterator, ParallelIterator};

struct TileBuffer {
    tile_x: usize,
    tile_y: usize,
    pixels: Vec<u8>,
    w: usize,
    h: usize,
}

#[derive(Clone)]
pub struct Texture {
    pub max_tile_x: usize,
    pub max_tile_y: usize,
    pub local_min: f64,
    pub local_max: f64,
    height_map: HeightMap,
    cache: HashMap<u64, Vec<Vec<TextureHandle>>>,
    pending: HashMap<u64, Receiver<TileBuffer>>,
}

impl Texture {
    pub const MAX_TEXTURE_SIDE: usize = 256;

    pub fn from_height_map(height_map: HeightMap) -> Self {
        Self {
            max_tile_x: height_map.width.div_ceil(Self::MAX_TEXTURE_SIDE),
            max_tile_y: height_map.height.div_ceil(Self::MAX_TEXTURE_SIDE),
            local_min: height_map.data.iter().fold(f64::INFINITY, |a, b| a.min(*b)),
            local_max: height_map
                .data
                .iter()
                .fold(f64::NEG_INFINITY, |a, b| a.max(*b)),
            height_map,
            cache: HashMap::new(),
            pending: HashMap::new(),
        }
    }

    fn spawn_worker(
        &self,
        gradient: HeightMapGradient,
        min_max: (f64, f64),
    ) -> Receiver<TileBuffer> {
        let (tx, rx) = unbounded();
        let height_map = self.height_map.clone();
        let max_tile_x = self.max_tile_x;
        let max_tile_y = self.max_tile_y;

        spawn(move || {
            let height = height_map.height;
            let width = height_map.width;
            let range = (min_max.1 - min_max.0).max(1e-10);
            let total_tiles = max_tile_x * max_tile_y;

            // Generates all tiles in parallel
            (0..total_tiles)
                .into_par_iter()
                .for_each_with(tx, |tx, idx| {
                    // Computes tile position and size
                    let tile_y = idx / max_tile_x;
                    let tile_x = idx % max_tile_x;
                    let y = tile_y * Texture::MAX_TEXTURE_SIDE;
                    let x = tile_x * Texture::MAX_TEXTURE_SIDE;
                    let h = (height - y).min(Texture::MAX_TEXTURE_SIDE);
                    let w = (width - x).min(Texture::MAX_TEXTURE_SIDE);
                    let mut pixels = Vec::with_capacity(w * h * 4);
                    let row_start_base = y * width;
                    let grad = gradient.clone();

                    // Gets the corresponding color pixels
                    for i in 0..h {
                        let row_idx = row_start_base + i * width;
                        for j in 0..w {
                            let depth = height_map.data[row_idx + x + j];
                            let t = ((depth - min_max.0) / range) as f32;
                            let rgba = grad.at(t).to_rgba8();
                            pixels.extend_from_slice(&rgba);
                        }
                    }

                    let _ = tx.send(TileBuffer {
                        tile_x,
                        tile_y,
                        pixels,
                        w,
                        h,
                    });
                });
        });

        rx
    }

    pub fn get(
        &mut self,
        ui: &mut Ui,
        gradient: HeightMapGradient,
        global_min_max: Option<(f64, f64)>,
    ) -> Option<&Vec<Vec<TextureHandle>>> {
        let min_max = global_min_max.unwrap_or((self.local_min, self.local_max));
        let round = |v: f64| (v * 1_000_000.0).round() as i64;

        // Computes texture hash
        let mut hasher = DefaultHasher::new();
        gradient
            .colors_iter(10)
            .for_each(|c| c.to_rgba8().hash(&mut hasher));
        round(min_max.0).hash(&mut hasher);
        round(min_max.1).hash(&mut hasher);
        let key = hasher.finish();

        // Returns from cache if possible
        if self.cache.contains_key(&key) && !self.pending.contains_key(&key) {
            return self.cache.get(&key);
        }

        // Starts backgroud generation if needed
        if !self.pending.contains_key(&key) {
            let rx = self.spawn_worker(gradient.clone(), min_max);
            let grid = vec![Vec::new(); self.max_tile_y];
            self.cache.insert(key, grid);
            self.pending.insert(key, rx);
        }

        // While generating...
        if let Some(rx) = self.pending.get(&key) {
            let grid = self.cache.get_mut(&key).unwrap();
            let mut finished = true;

            for tile in rx.try_iter() {
                let image = ColorImage::from_rgba_unmultiplied([tile.w, tile.h], &tile.pixels);

                let id = format!(
                    "hmt_{}_{}_{}_{}",
                    key,
                    tile.tile_x,
                    tile.tile_y,
                    Self::MAX_TEXTURE_SIDE
                );

                let handle = ui.ctx().load_texture(&id, image, TextureOptions::LINEAR);

                if grid[tile.tile_y].len() <= tile.tile_x {
                    grid[tile.tile_y].resize(tile.tile_x + 1, handle.clone());
                }

                grid[tile.tile_y][tile.tile_x] = handle;
            }

            // crude completion check
            for row in grid.iter() {
                if row.len() < self.max_tile_x {
                    finished = false;
                    break;
                }
            }

            if finished {
                self.pending.remove(&key);
                return self.cache.get(&key);
            }
        }

        None
    }
}
