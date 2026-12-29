//! Proof that the vendored Solar Linear icons really load, without opening a window.
//!
//! `install_image_loaders` is what makes the `.svg` bytes decodable; these tests run it on a bare
//! [`egui::Context`] and then ask the context to decode each embedded icon (PLAN M3.1 R7).

use app::icons::Icon;
use eframe::egui;

/// One icon's embedded bytes, with the URI the loader will see.
fn embedded(icon: Icon) -> (String, egui::load::Bytes) {
    match icon.source() {
        egui::ImageSource::Bytes { uri, bytes } => (uri.to_string(), bytes),
        egui::ImageSource::Uri(uri) => panic!(
            "`{}` is a path, not embedded bytes: {uri}",
            icon.file_name()
        ),
        egui::ImageSource::Texture(_) => panic!("`{}` is already a texture", icon.file_name()),
    }
}

#[test]
fn every_embedded_icon_still_names_its_svg_file() {
    for icon in Icon::ALL {
        let (uri, _bytes) = embedded(icon);
        assert!(
            uri.ends_with(icon.file_name()),
            "`{}` should point at its own file, got `{uri}`",
            icon.file_name()
        );
        assert!(
            uri.ends_with(".svg"),
            "the SVG loader only accepts a `.svg` extension: `{uri}`"
        );
    }
}

#[test]
fn the_svg_loader_decodes_every_embedded_icon() {
    let ctx = egui::Context::default();
    egui_extras::install_image_loaders(&ctx);

    for icon in Icon::ALL {
        let (uri, bytes) = embedded(icon);
        // `include_image!` carries the bytes in the binary; the loader looks them up by URI.
        ctx.include_bytes(uri.clone(), bytes);
        let loaded = ctx.try_load_image(&uri, egui::load::SizeHint::default());

        let image = match loaded {
            Ok(egui::load::ImagePoll::Ready { image }) => image,
            Ok(egui::load::ImagePoll::Pending { .. }) => {
                panic!(
                    "`{}` is still pending: the loader never ran",
                    icon.file_name()
                )
            }
            Err(error) => panic!("`{}` did not load: {error}", icon.file_name()),
        };

        let size = image.resolution();
        assert_eq!(
            (size[0], size[1]),
            (24, 24),
            "`{}` keeps the vendored 24x24 viewBox",
            icon.file_name()
        );

        // Monochrome line art: at least one stroke pixel and a transparent background.
        let painted = image.pixels().iter().filter(|pixel| pixel.a() > 0).count();
        assert!(
            painted > 0,
            "`{}` decoded to an empty image; the SVG did not render",
            icon.file_name()
        );
        assert!(
            painted < 24 * 24,
            "`{}` should be line art, not a filled square",
            icon.file_name()
        );
    }
}

#[test]
fn installing_the_loaders_twice_is_harmless() {
    let ctx = egui::Context::default();
    egui_extras::install_image_loaders(&ctx);
    egui_extras::install_image_loaders(&ctx);

    let (uri, bytes) = embedded(Icon::Done);
    ctx.include_bytes(uri.clone(), bytes);
    assert!(
        ctx.try_load_image(&uri, egui::load::SizeHint::default())
            .is_ok(),
        "a second install must not break the SVG loader"
    );
}
