use std::sync::OnceLock;

use crate::bitmaps;
use crate::cart::{
    CART_H, CART_W, DISC_CENTRE, DISC_HOLE_R, DISC_OUTER_R, DISC_PRINT_INNER_R, DISC_PRINT_OUTER_R,
    DISC_SIZE, GB_CART_H, GB_CART_W, NES_CART_H, NES_CART_W, PSX_CASE_H, PSX_CASE_W, SNES_CART_H,
    SNES_CART_W,
};

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum GbShell {
    Notched,
    Rounded,
}

pub fn silhouette(w: u32, h: u32) -> Vec<u8> {
    alpha(bitmaps::gba_cart(), w, h)
}

pub fn gb_silhouette(shell: GbShell, w: u32, h: u32) -> Vec<u8> {
    let src = match shell {
        GbShell::Notched => bitmaps::gb_cart(),
        GbShell::Rounded => bitmaps::gbc_cart(),
    };
    alpha(src, w, h)
}

fn alpha(rgba: &[u8], w: u32, h: u32) -> Vec<u8> {
    debug_assert_eq!(rgba.len(), (w * h * 4) as usize);
    rgba.iter().skip(3).step_by(4).copied().collect()
}

pub(crate) fn cart_mask() -> &'static [u8] {
    static MASK: OnceLock<Vec<u8>> = OnceLock::new();
    MASK.get_or_init(|| silhouette(CART_W, CART_H))
}

pub(crate) fn gb_cart_mask(shell: GbShell) -> &'static [u8] {
    static NOTCHED: OnceLock<Vec<u8>> = OnceLock::new();
    static ROUNDED: OnceLock<Vec<u8>> = OnceLock::new();
    let lock = match shell {
        GbShell::Notched => &NOTCHED,
        GbShell::Rounded => &ROUNDED,
    };
    lock.get_or_init(|| gb_silhouette(shell, GB_CART_W, GB_CART_H))
}

pub(crate) fn snes_cart_mask() -> &'static [u8] {
    static MASK: OnceLock<Vec<u8>> = OnceLock::new();
    MASK.get_or_init(|| alpha(bitmaps::snes_cart(), SNES_CART_W, SNES_CART_H))
}

pub(crate) fn snes_label_mask() -> &'static [u8] {
    static MASK: OnceLock<Vec<u8>> = OnceLock::new();
    MASK.get_or_init(|| alpha(bitmaps::snes_cart_label(), SNES_CART_W, SNES_CART_H))
}

pub(crate) fn nes_cart_mask() -> &'static [u8] {
    static MASK: OnceLock<Vec<u8>> = OnceLock::new();
    MASK.get_or_init(|| alpha(bitmaps::nes_cart(), NES_CART_W, NES_CART_H))
}

pub(crate) fn case_mask() -> &'static [u8] {
    static MASK: OnceLock<Vec<u8>> = OnceLock::new();
    MASK.get_or_init(|| alpha(bitmaps::psx_case(), PSX_CASE_W, PSX_CASE_H))
}

fn disc_cover(inner: f32, outer: f32) -> Vec<u8> {
    let mut out = Vec::with_capacity((DISC_SIZE * DISC_SIZE) as usize);
    for y in 0..DISC_SIZE {
        for x in 0..DISC_SIZE {
            let d = (x as f32 + 0.5 - DISC_CENTRE).hypot(y as f32 + 0.5 - DISC_CENTRE);
            let cover = (outer + 0.5 - d).clamp(0.0, 1.0) * (d - inner + 0.5).clamp(0.0, 1.0);
            out.push((cover * 255.0).round() as u8);
        }
    }
    out
}

/// The disc's outline: round, with its centre hole cut out. The clear hub is inside it.
pub(crate) fn disc_mask() -> &'static [u8] {
    static MASK: OnceLock<Vec<u8>> = OnceLock::new();
    MASK.get_or_init(|| disc_cover(DISC_HOLE_R, DISC_OUTER_R))
}

/// Where a disc's label art shows: the printable ring, between the rim and the hub.
pub(crate) fn disc_print_mask() -> &'static [u8] {
    static MASK: OnceLock<Vec<u8>> = OnceLock::new();
    MASK.get_or_init(|| disc_cover(DISC_PRINT_INNER_R, DISC_PRINT_OUTER_R))
}
