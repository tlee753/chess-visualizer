//! Saves the board area of a window screenshot as a PNG.

use std::fs::File;
use std::io::BufWriter;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use iced::Rectangle;
use iced::window::Screenshot;

/// Crops `shot` to `bounds` (logical pixels) and writes it next to the
/// executable as `<name>.png`, or `position-<unix time>.png` without a name.
pub fn save(shot: &Screenshot, bounds: Rectangle, name: Option<&str>) -> Result<PathBuf, String> {
    let scale = shot.scale_factor;
    let x = (bounds.x * scale).round().max(0.0) as u32;
    let y = (bounds.y * scale).round().max(0.0) as u32;
    let region = Rectangle {
        x,
        y,
        width: ((bounds.width * scale).round() as u32).min(shot.size.width.saturating_sub(x)),
        height: ((bounds.height * scale).round() as u32).min(shot.size.height.saturating_sub(y)),
    };
    let board = shot.crop(region).map_err(|e| format!("{e:?}"))?;

    let dir = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .parent()
        .ok_or("Could not find the program's folder")?
        .to_path_buf();
    let file_name = match name {
        Some(name) => format!("{name}.png"),
        None => {
            let secs = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
            format!("position-{secs}.png")
        }
    };
    let path = dir.join(file_name);

    let file = File::create(&path).map_err(|e| e.to_string())?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), board.size.width, board.size.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .and_then(|mut writer| writer.write_image_data(&board.rgba))
        .map_err(|e| e.to_string())?;

    Ok(path)
}
