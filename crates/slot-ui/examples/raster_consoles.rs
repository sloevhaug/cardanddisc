//! Rasterise the SNES cart, NES cart and PSX disc SVGs into the repo's `assets/` folder.
//!
//!     cargo run -p slot-ui --example raster_consoles [PREVIEW_DIR]
//!
//! Slot loads `assets/{snes_cart,nes_cart,psx_disc}.png` and their `_gloss.png` overlays, never the
//! SVGs. With a preview directory, each is also written there
//! at 2x.

use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};

const ART: [(&str, &str, u32, u32); 6] = [
    ("snes_cart", "snes_cart.svg", 360, 245),
    ("snes_cart_gloss", "snes_cart_gloss.svg", 360, 245),
    ("nes_cart", "nes_cart.svg", 300, 333),
    ("nes_cart_gloss", "nes_cart_gloss.svg", 300, 333),
    ("psx_disc", "psx_disc.svg", 320, 320),
    ("psx_disc_gloss", "psx_disc_gloss.svg", 320, 320),
];

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let svgs = root.join("assets");
    let out = root.join("../../assets");
    let preview = std::env::args().nth(1).map(PathBuf::from);
    for (name, svg, w, h) in ART {
        let text = std::fs::read_to_string(svgs.join(svg)).unwrap();
        write_png(&out.join(format!("{name}.png")), &render(&text, w, h), w, h);
        println!("{name}.png {w}x{h}");
        if let Some(dir) = &preview {
            std::fs::create_dir_all(dir).unwrap();
            write_png(
                &dir.join(format!("template_{name}_2x.png")),
                &render(&text, w * 2, h * 2),
                w * 2,
                h * 2,
            );
        }
    }
}

fn render(svg: &str, w: u32, h: u32) -> Vec<u8> {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default()).expect("svg");
    let mut pixmap = resvg::tiny_skia::Pixmap::new(w, h).expect("pixmap");
    let size = tree.size();
    let scale =
        resvg::tiny_skia::Transform::from_scale(w as f32 / size.width(), h as f32 / size.height());
    resvg::render(&tree, scale, &mut pixmap.as_mut());
    let mut rgba = pixmap.data().to_vec();
    for px in rgba.chunks_exact_mut(4) {
        let a = px[3];
        if a == 0 || a == 255 {
            continue;
        }
        for c in &mut px[..3] {
            *c = ((*c as u32 * 255 + a as u32 / 2) / a as u32).min(255) as u8;
        }
    }
    rgba
}

fn write_png(path: &Path, rgba: &[u8], w: u32, h: u32) {
    let file = File::create(path).unwrap();
    let mut enc = png::Encoder::new(BufWriter::new(file), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(rgba).unwrap();
}
