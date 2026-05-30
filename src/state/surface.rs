use std::{
    collections::HashMap,
    fs::File,
    hash::{DefaultHasher, Hash, Hasher},
    io::{BufRead, BufReader, Error, ErrorKind, Read, Result},
    path::Path,
    sync::{Arc, OnceLock},
};

use rayon::iter::{IndexedParallelIterator, IntoParallelRefIterator, ParallelIterator};

pub struct SurfaceSnapshot {
    pub width: usize,
    pub height: usize,

    pub data: Arc<[f32]>,

    pub min: f32,
    pub max: f32,

    pub key: u64,
}

pub struct Surface {
    width: usize,
    height: usize,

    heightmap: Vec<f32>,
    corrections: Vec<Box<dyn Correction>>,
    snapshot_cache: HashMap<u64, Arc<SurfaceSnapshot>>,
}

pub struct SurfaceLoader;

impl SurfaceLoader {
    pub fn from_path(path: &Path) -> Result<Surface> {
        match path.extension().and_then(|e| e.to_str()) {
            Some("txt") => Self::from_txt(path),
            Some("bin") => Self::from_bin(path),
            _ => Err(Error::new(
                ErrorKind::InvalidFilename,
                "Extention not supported",
            )),
        }
    }

    fn from_txt(path: &Path) -> Result<Surface> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);

        let lines: Vec<String> = reader.lines().collect::<Result<Vec<_>>>()?;

        if lines.is_empty() {
            return Err(Error::new(ErrorKind::InvalidData, "Empty file"));
        }

        let first_line_width = lines[0].split_whitespace().count();

        if first_line_width == 0 {
            return Err(Error::new(ErrorKind::InvalidData, "First line is empty"));
        }

        let parsed_rows: Vec<Vec<f32>> = lines
            .par_iter()
            .enumerate()
            .map(|(idx, line)| {
                if line.trim().is_empty() {
                    return Ok(Vec::new());
                }

                let row: Vec<f32> = line
                    .split_whitespace()
                    .map(|s| {
                        s.parse::<f32>().map_err(|e| {
                            Error::new(
                                ErrorKind::InvalidData,
                                format!("Invalid float at line {}: {}", idx + 1, e),
                            )
                        })
                    })
                    .collect::<Result<Vec<_>>>()?;

                if row.len() != first_line_width {
                    return Err(Error::new(
                        ErrorKind::InvalidData,
                        format!(
                            "Inconsistent row width at line {}: expected {}, got {}",
                            idx + 1,
                            first_line_width,
                            row.len()
                        ),
                    ));
                }

                Ok(row)
            })
            .collect::<Result<Vec<_>>>()?;

        let valid_rows: Vec<Vec<f32>> = parsed_rows.into_iter().filter(|r| !r.is_empty()).collect();

        if valid_rows.is_empty() {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "No valid data rows found",
            ));
        }

        let height = valid_rows.len();
        let width = first_line_width;
        let heightmap = valid_rows.into_iter().flatten().collect();

        Ok(Surface::new(width, height, heightmap))
    }

    fn from_bin(path: &Path) -> Result<Surface> {
        let mut file = File::open(path)?;

        let mut header = [0u8; 16];
        file.read_exact(&mut header)?;

        let width = u64::from_le_bytes(header[0..8].try_into().unwrap()) as usize;
        let height = u64::from_le_bytes(header[8..16].try_into().unwrap()) as usize;

        let expected = width * height;

        let mut buf = Vec::new();
        file.read_to_end(&mut buf)?;

        if buf.len() != expected * 4 {
            panic!("Corrupted file: size mismatch");
        }

        let heightmap = buf
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes(c.try_into().unwrap()))
            .collect();

        Ok(Surface::new(width, height, heightmap))
    }
}

impl Surface {
    pub fn new(width: usize, height: usize, heightmap: Vec<f32>) -> Self {
        assert_eq!(heightmap.len(), width * height);

        Self {
            width,
            height,
            heightmap,
            corrections: Vec::new(),
            snapshot_cache: HashMap::new(),
        }
    }

    pub fn add_correction(&mut self, correction: Box<dyn Correction>) -> usize {
        self.corrections.push(correction);
        self.corrections.len() - 1
    }

    pub fn remove_correction(
        &mut self,
        index: usize,
    ) -> std::result::Result<Box<dyn Correction>, String> {
        if self.corrections.len() > index {
            Ok(self.corrections.remove(index))
        } else {
            Err("No such Correction".to_owned())
        }
    }

    pub fn get_cache_key(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        self.width.hash(&mut hasher);
        self.height.hash(&mut hasher);
        for correction in &self.corrections {
            correction.hash(&mut hasher);
        }
        hasher.finish()
    }

    pub fn bake(&mut self) -> Arc<SurfaceSnapshot> {
        let cache_key = self.get_cache_key();

        if !self.snapshot_cache.contains_key(&cache_key) {
            let width = self.width;
            let height = self.height;

            let mut out = vec![0.0f32; self.heightmap.len()];

            let mut min = f32::INFINITY;
            let mut max = f32::NEG_INFINITY;

            // 1) Apply corrections + compute min/max in one pass
            for y in 0..height {
                for x in 0..width {
                    let idx = y * width + x;

                    let mut h = self.heightmap[idx];

                    for c in &self.corrections {
                        h = c.apply(&self, x, y, h);
                    }

                    out[idx] = h;

                    if h < min {
                        min = h;
                    }
                    if h > max {
                        max = h;
                    }
                }
            }

            self.snapshot_cache.insert(
                cache_key,
                Arc::new(SurfaceSnapshot {
                    width,
                    height,
                    data: out.into(),
                    min,
                    max,
                    key: cache_key,
                }),
            );
        }

        self.snapshot_cache
            .get(&cache_key)
            .expect("cache key must exist after insert")
            .clone()
    }
}

impl SurfaceSnapshot {
    #[inline(always)]
    fn idx(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }

    pub fn height(&self, x: usize, y: usize) -> f32 {
        self.data[self.idx(x, y)]
    }
}

pub trait Correction: Send + Sync {
    fn apply(&self, s: &Surface, x: usize, y: usize, h: f32) -> f32;
    fn hash(&self, state: &mut dyn Hasher);
}

pub struct ClampCorrection {
    pub min: f32,
    pub max: f32,
}

impl Correction for ClampCorrection {
    fn apply(&self, s: &Surface, _x: usize, _y: usize, h: f32) -> f32 {
        h.clamp(self.min, self.max)
    }

    fn hash(&self, state: &mut dyn Hasher) {
        state.write_u32(self.min.to_bits());
        state.write_u32(self.max.to_bits());
        state.write_u8(1);
    }
}

pub struct PlaneCorrection {
    pub slope_x: Option<f32>,
    pub slope_y: Option<f32>,
    pub offset: Option<f32>,
    resolved: OnceLock<(f32, f32, f32)>,
}

impl PlaneCorrection {
    pub fn new(slope_x: Option<f32>, slope_y: Option<f32>, offset: Option<f32>) -> Self {
        Self {
            slope_x,
            slope_y,
            offset,
            resolved: OnceLock::new(),
        }
    }

    fn coefficients(&self, s: &Surface) -> (f32, f32, f32) {
        *self
            .resolved
            .get_or_init(|| match (self.slope_x, self.slope_y, self.offset) {
                (Some(mx), Some(my), Some(b)) => (mx, my, b),

                _ => {
                    let w = s.width - 1;
                    let h = s.height - 1;

                    let h00 = s.heightmap[0];
                    let h10 = s.heightmap[w];
                    let h01 = s.heightmap[h * s.width];
                    let h11 = s.heightmap[h * s.width + w];

                    let slope_x = ((h10 - h00) + (h11 - h01)) * 0.5 / w as f32;
                    let slope_y = ((h01 - h00) + (h11 - h10)) * 0.5 / h as f32;
                    let offset = h00;

                    (slope_x, slope_y, offset)
                }
            })
    }
}

impl Correction for PlaneCorrection {
    fn apply(&self, s: &Surface, x: usize, y: usize, h: f32) -> f32 {
        let (slope_x, slope_y, offset) = self.coefficients(s);

        h - (slope_x * x as f32 + slope_y * y as f32 + offset)
    }

    fn hash(&self, state: &mut dyn Hasher) {
        match self.slope_x {
            Some(v) => {
                state.write_u8(1);
                state.write_u32(v.to_bits());
            }
            None => state.write_u8(0),
        }

        match self.slope_y {
            Some(v) => {
                state.write_u8(1);
                state.write_u32(v.to_bits());
            }
            None => state.write_u8(0),
        }

        match self.offset {
            Some(v) => {
                state.write_u8(1);
                state.write_u32(v.to_bits());
            }
            None => state.write_u8(0),
        }

        state.write_u8(2);
    }
}

pub enum ReferenceMode {
    Manual(f32),
    Mean,
    MidRange,
    Min,
}

pub struct ZReferenceCorrection {
    pub mode: ReferenceMode,
    cached_reference: OnceLock<f32>,
}

impl ZReferenceCorrection {
    pub fn new(mode: ReferenceMode) -> Self {
        Self {
            mode,
            cached_reference: OnceLock::new(),
        }
    }

    fn reference(&self, s: &Surface) -> f32 {
        *self.cached_reference.get_or_init(|| match self.mode {
            ReferenceMode::Manual(v) => v,

            ReferenceMode::Mean => {
                let sum: f32 = s.heightmap.iter().copied().sum();
                sum / s.heightmap.len() as f32
            }

            ReferenceMode::MidRange => {
                let mut min = f32::INFINITY;
                let mut max = f32::NEG_INFINITY;

                for &h in &s.heightmap {
                    min = min.min(h);
                    max = max.max(h);
                }

                (min + max) * 0.5
            }

            ReferenceMode::Min => s.heightmap.iter().copied().fold(f32::INFINITY, f32::min),
        })
    }
}

impl Correction for ZReferenceCorrection {
    fn apply(&self, s: &Surface, _x: usize, _y: usize, h: f32) -> f32 {
        h - self.reference(s)
    }

    fn hash(&self, state: &mut dyn Hasher) {
        match self.mode {
            ReferenceMode::Manual(v) => {
                state.write_u8(0);
                state.write_u32(v.to_bits());
            }

            ReferenceMode::Mean => {
                state.write_u8(1);
            }

            ReferenceMode::MidRange => {
                state.write_u8(2);
            }

            ReferenceMode::Min => {
                state.write_u8(3);
            }
        }

        state.write_u8(3);
    }
}
