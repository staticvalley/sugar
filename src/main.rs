use anyhow::{Result, bail};
use clap::Parser;
use std::path::PathBuf;
use sugar::{color::ColorFormat, data::parse_csv};

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Args {
    /// point csv path
    #[arg(value_parser = Args::validate_path)]
    path: PathBuf,

    /// color format (hex/rgb)
    #[arg(short, long, value_enum, default_value_t = ColorFormat::Hex)]
    color_format: ColorFormat,
}

impl Args {
    fn validate_path(path_str: &str) -> Result<PathBuf> {
        let path = PathBuf::from(path_str);
        if path.exists() && path.is_file() {
            Ok(path)
        } else {
            bail!("file \"{}\" does not exist", path_str)
        }
    }
}

fn main() -> Result<()> {
    let args = Args::parse();
    println!("{:?} {:?}", args.path, args.color_format);
    let points = parse_csv(&args.path, args.color_format)?;
    println!("{:?}", points);
    Ok(())
}
