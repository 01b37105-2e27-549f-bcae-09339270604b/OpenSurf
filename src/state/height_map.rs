use std::fs::{File};
use std::io::{BufRead, BufReader, Read, Result, Error, Write, ErrorKind};
use std::path::{Path, PathBuf};

use rayon::iter::{IndexedParallelIterator, IntoParallelRefIterator, ParallelIterator};

#[derive(Clone)]
pub struct HeightMap {
    pub width: usize,
    pub height: usize,
    pub data: Vec<f64>,
}

impl HeightMap {
    /// Main entry point
    pub fn from_paths(path: &Path, storage_dir: &str) -> Result<Self> {
        let save_path = Self::save_path(path, Path::new(storage_dir));
        if save_path.exists() {
            Self::load_bin(&save_path)
        } else {
            let map = match path.extension().and_then(|s| s.to_str()) {
                Some("bin") => Self::load_bin(path),
                Some("txt") => Self::parse_txt(path),
                _ => Err(Error::new(ErrorKind::InvalidInput,
                    "Unsupported file format. Use .txt or .bin"
                )),
            }?;
            map.save_bin(&save_path)?;
            Ok(map)
        }
    }

    /// Builds ./storage/filename.bin from path/to/filename.*
    fn save_path(path: &Path, storage_dir: &Path) -> PathBuf {
        let filename = path
            .file_stem()
            .expect("Invalid filename");

        let mut out = storage_dir.join(filename);
        out.set_extension("bin");
        out
    }

    /// Parse TXT file
    fn parse_txt(path: &Path) -> Result<Self> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);

        let lines: Vec<String> = reader
            .lines()
            .collect::<Result<Vec<_>>>()?;

        if lines.is_empty() {
            return Err(Error::new(ErrorKind::InvalidData, "Empty file"));
        }

        let first_line_width = lines[0]
            .split_whitespace()
            .count();
        
        if first_line_width == 0 {
            return Err(Error::new(ErrorKind::InvalidData, "First line is empty"));
        }

        let parsed_rows: Vec<Vec<f64>> = lines
            .par_iter()
            .enumerate()
            .map(|(idx, line)| {
                if line.trim().is_empty() {
                    return Ok(Vec::new());
                }

                let row: Vec<f64> = line
                    .split_whitespace()
                    .map(|s| s.parse::<f64>().map_err(|e| {
                        Error::new(ErrorKind::InvalidData, format!("Invalid float at line {}: {}", idx + 1, e))
                    }))
                    .collect::<Result<Vec<_>>>()?;

                // Validate row width (only needed for non-empty lines)
                if row.len() != first_line_width {
                    return Err(Error::new(
                        ErrorKind::InvalidData,
                        format!("Inconsistent row width at line {}: expected {}, got {}", idx + 1, first_line_width, row.len())
                    ));
                }

                Ok(row)
            })
            .collect::<Result<Vec<_>>>()?;

        let valid_rows: Vec<Vec<f64>> = parsed_rows.into_iter().filter(|r| !r.is_empty()).collect();
        
        if valid_rows.is_empty() {
            return Err(Error::new(ErrorKind::InvalidData, "No valid data rows found"));
        }

        let height = valid_rows.len();
        let width = first_line_width;
        
        let data: Vec<f64> = valid_rows.into_iter().flatten().collect();

        Ok(Self { width, height, data })
    }

    /// Save binary
    fn save_bin(&self, path: &Path) -> std::io::Result<()> {
        let mut file = File::create(path)?;

        file.write_all(&(self.width as u64).to_le_bytes())?;
        file.write_all(&(self.height as u64).to_le_bytes())?;

        const BUFFER_SIZE: usize = 1024 * 1024; 
        let mut buffer = Vec::with_capacity(BUFFER_SIZE);

        for v in &self.data {
            buffer.extend_from_slice(&v.to_le_bytes());
            
            if buffer.len() >= BUFFER_SIZE {
                file.write_all(&buffer)?;
                buffer.clear();
            }
        }

        if !buffer.is_empty() {
            file.write_all(&buffer)?;
        }

        file.flush()?;
        Ok(())
    }

    /// Load binary
    fn load_bin(path: &Path) -> std::io::Result<Self> {
        let mut file = File::open(path)?;

        let mut header = [0u8; 16];
        file.read_exact(&mut header)?;

        let width = u64::from_le_bytes(header[0..8].try_into().unwrap()) as usize;
        let height = u64::from_le_bytes(header[8..16].try_into().unwrap()) as usize;

        let expected = width * height;

        let mut buf = Vec::new();
        file.read_to_end(&mut buf)?;

        if buf.len() != expected * 8 {
            panic!("Corrupted file: size mismatch");
        }

        let data = buf
            .chunks_exact(8)
            .map(|c| f64::from_le_bytes(c.try_into().unwrap()))
            .collect();

        Ok(Self { width, height, data })
    }
}
