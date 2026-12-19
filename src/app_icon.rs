use eframe::egui::IconData;

const SVG: &[u8] = include_bytes!("../assets/circle-black-white.svg");

fn rgba(size: u32) -> Vec<u8> {
    let tree = resvg::usvg::Tree::from_data(SVG, &resvg::usvg::Options::default())
        .expect("valid Cadence SVG icon");
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size).expect("nonzero icon size");
    let scale = size as f32 / tree.size().width();
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let mut pixels = pixmap.take();
    for pixel in pixels.chunks_exact_mut(4) {
        let alpha = pixel[3] as u32;
        if alpha > 0 && alpha < 255 {
            for channel in &mut pixel[..3] {
                *channel = ((*channel as u32 * 255 + alpha / 2) / alpha).min(255) as u8;
            }
        }
    }
    pixels
}

pub fn icon_data(size: u32) -> IconData {
    IconData {
        rgba: rgba(size),
        width: size,
        height: size,
    }
}

#[cfg(windows)]
pub fn tray_icon(size: u32) -> tray_icon::Icon {
    tray_icon::Icon::from_rgba(rgba(size), size, size).expect("valid Cadence tray icon")
}
