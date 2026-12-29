//! Writes `assets/icons/tray/target-harian.ico` from one vendored Solar icon.
//!
//! A one-off asset generator, run by hand: `cargo run -p app --example tray_icon`. It reads the SVG,
//! replaces `currentColor` with the tray colour (the SVG file itself is not edited), rasterises it at
//! 16 and 32 px with the same `egui_extras` loader the app uses, and writes a two-image ICO. Nothing
//! in the build runs this and it adds no dependency (PLAN M5.1 R8).

use std::path::PathBuf;

use eframe::egui;

/// The vendored Solar Linear icon the tray image is derived from.
const SOURCE: &str = "assets/icons/solar/checklist-linear.svg";
/// The solid colour, readable on a light and on a dark taskbar.
const TINT: &str = "#3B82F6";
/// The two sizes the ICO carries.
const SIZES: [u32; 2] = [16, 32];
/// The committed file.
const OUTPUT: &str = "assets/icons/tray/target-harian.ico";

fn main() -> Result<(), String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let svg =
        std::fs::read_to_string(root.join(SOURCE)).map_err(|error| format!("{SOURCE}: {error}"))?;
    let tinted = svg.replace("currentColor", TINT);

    let mut images = Vec::new();
    for size in SIZES {
        let image = egui_extras::image::load_svg_bytes_with_size(
            tinted.as_bytes(),
            egui::SizeHint::Width(size),
            &Default::default(),
        )?;
        images.push((size, image));
    }

    let ico = build_ico(&images);
    let output = root.join(OUTPUT);
    if let Some(parent) = output.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("{}: {error}", parent.display()))?;
    }
    std::fs::write(&output, &ico).map_err(|error| format!("{}: {error}", output.display()))?;
    println!("wrote {} ({} bytes)", output.display(), ico.len());
    Ok(())
}

/// One ICO file: the directory, then one 32-bit BMP image per size.
fn build_ico(images: &[(u32, egui::ColorImage)]) -> Vec<u8> {
    let payloads: Vec<Vec<u8>> = images.iter().map(|(_, image)| bmp_image(image)).collect();

    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_le_bytes()); // reserved
    out.extend_from_slice(&1u16.to_le_bytes()); // type: icon
    out.extend_from_slice(&(images.len() as u16).to_le_bytes());

    let mut offset = 6 + 16 * images.len();
    for ((size, _), payload) in images.iter().zip(&payloads) {
        // A width of 256 is stored as 0; the two sizes here are 16 and 32.
        out.push(if *size >= 256 { 0 } else { *size as u8 });
        out.push(if *size >= 256 { 0 } else { *size as u8 });
        out.push(0); // palette colours
        out.push(0); // reserved
        out.extend_from_slice(&1u16.to_le_bytes()); // planes
        out.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
        out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        out.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += payload.len();
    }
    for payload in &payloads {
        out.extend_from_slice(payload);
    }
    out
}

/// One image as an ICO entry: a BMP header, bottom-up BGRA pixels, then the AND mask.
fn bmp_image(image: &egui::ColorImage) -> Vec<u8> {
    let width = image.width() as u32;
    let height = image.height() as u32;
    let mask_row = width.div_ceil(32) * 4;
    let mask_size = mask_row * height;
    let pixel_size = width * height * 4;

    let mut out = Vec::new();
    out.extend_from_slice(&40u32.to_le_bytes()); // header size
    out.extend_from_slice(&(width as i32).to_le_bytes());
    out.extend_from_slice(&((height * 2) as i32).to_le_bytes()); // XOR plus AND
    out.extend_from_slice(&1u16.to_le_bytes()); // planes
    out.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
    out.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    out.extend_from_slice(&(pixel_size + mask_size).to_le_bytes());
    out.extend_from_slice(&0i32.to_le_bytes()); // pixels per metre, x
    out.extend_from_slice(&0i32.to_le_bytes()); // pixels per metre, y
    out.extend_from_slice(&0u32.to_le_bytes()); // palette colours
    out.extend_from_slice(&0u32.to_le_bytes()); // important colours

    // Bottom-up rows, BGRA. `Color32` holds premultiplied channels, so each colour is divided back
    // by its alpha before it is written: a BMP inside an ICO expects straight alpha, and Windows
    // would otherwise multiply the alpha in twice (R-1).
    for row in (0..height as usize).rev() {
        for column in 0..width as usize {
            let [red, green, blue, alpha] =
                image.pixels()[row * width as usize + column].to_array();
            let [red, green, blue] = straight(red, green, blue, alpha);
            out.extend_from_slice(&[blue, green, red, alpha]);
        }
    }
    // The AND mask is all zeros: the alpha channel decides transparency.
    out.resize(out.len() + mask_size as usize, 0);
    out
}

/// The straight (unmultiplied) colour of one premultiplied pixel (R-1).
///
/// A fully transparent pixel holds no colour, so its channels become zero; every other channel is
/// scaled back up by `255 / alpha` and clamped at 255.
fn straight(red: u8, green: u8, blue: u8, alpha: u8) -> [u8; 3] {
    if alpha == 0 {
        return [0, 0, 0];
    }
    if alpha == 255 {
        return [red, green, blue];
    }
    let channel = |value: u8| {
        let scaled = u32::from(value) * 255 + u32::from(alpha) / 2;
        (scaled / u32::from(alpha)).min(255) as u8
    };
    [channel(red), channel(green), channel(blue)]
}
