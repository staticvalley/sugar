use anyhow::{Result, anyhow, bail};
use clap::ValueEnum;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum ColorFormat {
    /// file uses hex codes [ie. #FFFFFF]
    Hex,
    /// file uses rgb codes [ie. (255,255,255)]
    RGB,
}

#[derive(Debug)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub fn try_from_hex(hex: &str) -> Result<Color> {
        let mut bytes = [0u8; 3];
        hex::decode_to_slice(hex.trim_start_matches('#'), &mut bytes as &mut [u8])?;
        Ok(Color {
            r: bytes[0],
            g: bytes[1],
            b: bytes[2],
        })
    }

    pub fn try_from_rgb(rgb: &str) -> Result<Color> {
        // note: something buggy here with the trim
        let values: Vec<&str> = rgb
            .trim_matches(|c: char| c.is_whitespace() || c == ',')
            .trim_matches(|c: char| matches!(c, '(' | ')'))
            .split(',')
            .map(|seg| seg.trim())
            .collect();

        if values.len() != 3 {
            bail!("invalid RGB string format: \"{}\"", rgb)
        }

        let mut bytes = [0u8; 3];
        for i in 0..3 {
            bytes[i] = values[i].parse::<u8>().map_err(|_err| {
                anyhow!(
                    "RGB color values must be between 0-255 (value provided: \"{}\")",
                    values[i]
                )
            })?
        }

        Ok(Color {
            r: bytes[0],
            g: bytes[1],
            b: bytes[2],
        })
    }
}
