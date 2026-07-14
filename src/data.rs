use crate::color::{Color, ColorFormat};
use anyhow::{Result, anyhow};
use std::{
    fs::File,
    io::{BufRead, BufReader},
    path::Path,
};

#[derive(Debug)]
pub struct Point {
    pub x: f32,
    pub y: f32,
    pub color: Color,
}

pub fn parse_csv(path: &Path, format: ColorFormat) -> Result<Vec<Point>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut points = Vec::new();
    for (i, line) in reader.lines().enumerate() {
        let line = line?;
        let point = parse_line(line.as_str(), i + 1, format)?;
        points.push(point);
    }
    Ok(points)
}

fn parse_line(line: &str, line_num: usize, format: ColorFormat) -> Result<Point> {
    // split by delim
    let mut segments = line.trim_end_matches(',').split(',');

    let x = segments
        .next()
        .ok_or_else(|| anyhow!("line {}: missing x", line_num))?
        .trim()
        .parse::<f32>()
        .map_err(|err| anyhow!("{}", err))?;

    let y = segments
        .next()
        .ok_or_else(|| anyhow!("line {}: missing y", line_num))?
        .trim()
        .parse()
        .map_err(|err| anyhow!("{}", err))?;

    let color_str = segments
        .next()
        .ok_or_else(|| anyhow!("line {}: missing color", line_num))?
        .trim();

    // parse color string based on format specified
    let color = match format {
        ColorFormat::Hex => Color::try_from_hex(color_str),
        ColorFormat::RGB => Color::try_from_rgb(color_str),
    }
    .map_err(|err| anyhow!("line {}: {}", line_num, err))?;

    Ok(Point { x, y, color })
}
