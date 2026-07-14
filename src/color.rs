use anyhow::{Result, bail};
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
        let values: Vec<&str> = rgb
            .trim_matches(|c| matches!(c, '(' | ')'))
            .split(',')
            .collect();

        if values.len() != 3 {
            bail!("invalid RGB string format: \"{}\"", rgb)
        }

        let mut bytes = [0u8; 3];
        for i in 0..3 {
            bytes[i] = values[i].parse::<u8>()?
        }

        Ok(Color {
            r: bytes[0],
            g: bytes[1],
            b: bytes[2],
        })
    }
}
