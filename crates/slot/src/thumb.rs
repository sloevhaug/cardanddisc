use slot_retro::{GBA_H, GBA_W};

const NATIVE_W: u32 = 360;
const NATIVE_H: u32 = 240;
const NATIVE_PICTURE_W: u32 = 320;

pub fn png(xrgb8888: &[u8]) -> Option<Vec<u8>> {
    sized_png(xrgb8888, (GBA_W, GBA_H))
}

pub fn sized_png(xrgb8888: &[u8], (w, h): (u32, u32)) -> Option<Vec<u8>> {
    let n = (w * h) as usize;
    if n == 0 || xrgb8888.len() < n * 4 {
        return None;
    }
    match (w, h) == (GBA_W, GBA_H) {
        true => encode(&bgr_to_rgb(&xrgb8888[..n * 4]), w, h),
        false => encode(&pillarboxed(xrgb8888, w, h), NATIVE_W, NATIVE_H),
    }
}

fn bgr_to_rgb(xrgb8888: &[u8]) -> Vec<u8> {
    let mut rgb = Vec::with_capacity(xrgb8888.len() / 4 * 3);
    for px in xrgb8888.chunks_exact(4) {
        rgb.extend_from_slice(&[px[2], px[1], px[0]]);
    }
    rgb
}

fn pillarboxed(xrgb8888: &[u8], w: u32, h: u32) -> Vec<u8> {
    let edge = (NATIVE_W - NATIVE_PICTURE_W) / 2;
    let mut rgb = vec![0u8; (NATIVE_W * NATIVE_H * 3) as usize];
    for y in 0..NATIVE_H {
        let row = (y * h / NATIVE_H) * w;
        for x in edge..edge + NATIVE_PICTURE_W {
            let at = ((row + (x - edge) * w / NATIVE_PICTURE_W) * 4) as usize;
            let out = ((y * NATIVE_W + x) * 3) as usize;
            rgb[out..out + 3].copy_from_slice(&[xrgb8888[at + 2], xrgb8888[at + 1], xrgb8888[at]]);
        }
    }
    rgb
}

fn encode(rgb: &[u8], w: u32, h: u32) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, w, h);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().ok()?;
    writer.write_image_data(rgb).ok()?;
    writer.finish().ok()?;
    Some(out)
}
