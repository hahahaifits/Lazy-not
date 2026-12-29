//! The committed tray icon holds a 16 px and a 32 px image (PLAN M5.1 R9e).
//!
//! The check is a pure ICO parse: no shell, no `HICON`, so it runs on any machine.

use app::tray;

const ICON: &[u8] = include_bytes!("../../../assets/icons/tray/target-harian.ico");

#[test]
fn the_tray_icon_holds_sixteen_and_thirty_two_pixel_images() {
    let sizes = tray::ico_sizes(ICON).expect("the ICO parses");
    assert!(sizes.contains(&16), "16 px image missing: {sizes:?}");
    assert!(sizes.contains(&32), "32 px image missing: {sizes:?}");
    assert_eq!(sizes.len(), 2, "exactly two images: {sizes:?}");
}

/// The smallest (16 px) image the shell uses at 100% DPI, with straight-alpha channels (R-1).
///
/// `egui::Color32` holds premultiplied channels, while a 32-bit BMP inside an ICO expects alpha to
/// be straight. The most opaque pixel therefore has to carry the documented `#3B82F6` itself, not
/// that colour scaled by its own alpha.
#[test]
fn the_sixteen_pixel_image_keeps_the_documented_colour() {
    let image = image_of(ICON, 16);
    let width = read_u32(image, 4) as usize;
    let height = read_u32(image, 8) as usize / 2; // XOR bitmap plus AND mask
    assert_eq!(
        read_u16(image, 14),
        32,
        "the image is a 32-bit BMP, not a palette one"
    );
    let pixels = image
        .get(40..40 + width * height * 4)
        .expect("the pixel array is complete");

    let mut best = [0u8; 4];
    for pixel in pixels.as_chunks::<4>().0 {
        if pixel[3] > best[3] {
            best = [pixel[0], pixel[1], pixel[2], pixel[3]];
        }
    }
    let [blue, green, red, alpha] = best;
    assert!(alpha > 0, "the 16 px image has one visible pixel");
    let channels = [
        ("red", i32::from(red), 59),
        ("green", i32::from(green), 130),
        ("blue", i32::from(blue), 246),
    ];
    for (name, channel, wanted) in channels {
        assert!(
            (channel - wanted).abs() <= 2,
            "the most opaque pixel is {name} {channel}, not {wanted} +-2: BGR ({blue}, {green}, {red}) at alpha {alpha}"
        );
    }
}

/// One image of the ICO whose directory entry names `width` pixels.
fn image_of(bytes: &[u8], width: u8) -> &[u8] {
    let count = read_u16(bytes, 4) as usize;
    for index in 0..count {
        let entry = 6 + index * 16;
        if bytes.get(entry) == Some(&width) {
            let size = read_u32(bytes, entry + 8) as usize;
            let offset = read_u32(bytes, entry + 12) as usize;
            return bytes
                .get(offset..offset + size)
                .expect("the entry fits inside the file");
        }
    }
    panic!("no entry of {width} px");
}

fn read_u16(bytes: &[u8], at: usize) -> u16 {
    let pair = bytes.get(at..at + 2).expect("two bytes");
    u16::from_le_bytes([pair[0], pair[1]])
}

fn read_u32(bytes: &[u8], at: usize) -> u32 {
    let quad = bytes.get(at..at + 4).expect("four bytes");
    u32::from_le_bytes([quad[0], quad[1], quad[2], quad[3]])
}
