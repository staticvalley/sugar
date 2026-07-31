use anyhow::{Result, bail};
use image::{Rgb, RgbImage};
use std::path::Path;

#[derive(Default, Debug, Copy, Clone)]
pub struct Point {
    pub x: usize,
    pub y: usize,
    pub color: [f32; 3],
}

pub struct SugarImage<'a> {
    pub buffer: RgbImage,
    pub points: &'a Vec<Point>,
}

impl<'a> SugarImage<'a> {
    pub fn new(width: u32, height: u32, points: &'a Vec<Point>) -> Self {
        Self {
            buffer: RgbImage::new(width, height),
            points: points,
        }
    }

    pub fn color_pixels(&mut self) {
        if self.points.is_empty() {
            //("cannot color image without any provided target points")
            for p in self.buffer.pixels_mut() {
                *p = Rgb([0, 0, 0]);
            }
        }

        for (px, py, pixel) in self.buffer.enumerate_pixels_mut() {
            let mut best_distance = i64::MAX;
            let mut best = self.points.first().unwrap();
            for point in self.points {
                let distance = compute_euclidean_distance(
                    px as i64,
                    py as i64,
                    point.x as i64,
                    point.y as i64,
                );
                if distance <= best_distance {
                    best_distance = distance;
                    best = point;
                }
            }
            // conversion from floating point color channels to u8 values
            *pixel = Rgb(best.color.map(|c| (c * 255.0).round() as u8));
        }
    }

    pub fn save(self, filepath: &str) -> Result<()> {
        let path = Path::new(filepath);
        self.buffer.save(path)?;
        Ok(())
    }
}

fn compute_euclidean_distance(x1: i64, y1: i64, x2: i64, y2: i64) -> i64 {
    i64::pow(x1 - x2, 2) + i64::pow(y1 - y2, 2)
}
