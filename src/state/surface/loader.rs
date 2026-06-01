use std::{
    fs::File,
    io::{BufRead, BufReader, Error, ErrorKind, Read, Result},
    path::Path,
};

use rayon::iter::{IndexedParallelIterator, IntoParallelRefIterator, ParallelIterator};

use super::surface::Surface;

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
