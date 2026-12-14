use slot_store::{Cart, Outline, Platform, ShellChoice, ShellFinish};
use slot_ui::{
    badge_corner, bare_face, cart_box, cart_face_with, disc_face_with, foot_y, label_size,
    nes_cart_shadow, psx_case_shadow, rest_y, snes_cart_shadow, writes_by_hand, Canvas, CartFace,
    CART_H, CASE_LABEL_W, CASE_LABEL_X, CASE_LABEL_Y, DISC_CENTRE, DISC_HOLE_R, DISC_HUB_R,
    DISC_LABEL_H, DISC_LABEL_W, DISC_OUTER_R, DISC_PRINT_INNER_R, DISC_PRINT_OUTER_R, DISC_SIZE,
    DISC_TITLE_H, DISC_TITLE_W, DISC_TITLE_X, DISC_TITLE_Y, GB_CART_H, NES_CART_H, NES_CART_W,
    NES_LABEL_H, NES_LABEL_W, NES_LABEL_X, NES_LABEL_Y, SNES_CART_H, SNES_CART_W, SNES_LABEL_H,
    SNES_LABEL_W, SNES_LABEL_X, SNES_LABEL_Y,
};

const MAGENTA: [u8; 3] = [0xd0, 0x20, 0xa0];

fn cart(platform: Platform, stem: &str) -> Cart {
    Cart {
        platform,
        stem: stem.into(),
        rom: format!("Games/X/{stem}.rom").into(),
        label: None,
        code: String::new(),
        shell: None,
        title: stem.to_uppercase(),
        tags: Vec::new(),
    }
}

fn art(w: u32, h: u32, px: impl Fn(u32, u32) -> [u8; 3]) -> Vec<u8> {
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let [r, g, b] = px(x, y);
            rgba.extend_from_slice(&[r, g, b, 255]);
        }
    }
    rgba
}

fn at(face: &CartFace, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * face.w + x) * 4) as usize;
    [
        face.rgba[i],
        face.rgba[i + 1],
        face.rgba[i + 2],
        face.rgba[i + 3],
    ]
}

fn solid(platform: Platform) -> CartFace {
    let c = cart(platform, "Probe");
    let (w, h) = label_size(&c);
    cart_face_with(&c, Some(art(w, h, |_, _| MAGENTA)))
}

fn solid_disc() -> CartFace {
    let c = cart(Platform::Psx, "Probe");
    let (w, h) = label_size(&c);
    disc_face_with(&c, Some(art(w, h, |_, _| MAGENTA)))
}

fn rect_of(platform: Platform) -> (u32, u32, u32, u32) {
    match platform {
        Platform::Psx => (CASE_LABEL_X, CASE_LABEL_Y, CASE_LABEL_W, CASE_LABEL_W),
        Platform::Snes => (SNES_LABEL_X, SNES_LABEL_Y, SNES_LABEL_W, SNES_LABEL_H),
        Platform::Nes => (NES_LABEL_X, NES_LABEL_Y, NES_LABEL_W, NES_LABEL_H),
        _ => unreachable!(),
    }
}

fn radius(x: u32, y: u32) -> f32 {
    (x as f32 + 0.5 - DISC_CENTRE).hypot(y as f32 + 0.5 - DISC_CENTRE)
}

#[test]
fn the_new_shapes_have_their_real_proportions() {
    assert_eq!(cart_box(Platform::Snes), (360, 223));
    assert_eq!(cart_box(Platform::Nes), (298, 333));
    assert_eq!(cart_box(Platform::Psx), (379, 333));
    let snes = SNES_CART_W as f32 / SNES_CART_H as f32;
    let nes = NES_CART_W as f32 / NES_CART_H as f32;
    assert!((snes - 156.0 / 96.7).abs() < 0.02, "SNES aspect {snes:.3}");
    assert!((nes - 119.2 / 133.4).abs() < 0.02, "NES aspect {nes:.3}");
    const { assert!(NES_CART_H <= GB_CART_H) };
}

#[test]
fn faces_are_the_size_of_their_box() {
    for p in [Platform::Snes, Platform::Nes, Platform::Psx] {
        let face = solid(p);
        assert_eq!((face.w, face.h), cart_box(p), "{p:?}");
        assert_eq!(face.rgba.len(), (face.w * face.h * 4) as usize, "{p:?}");
    }
}

#[test]
fn the_cart_label_is_inside_the_silhouette_and_inside_its_well() {
    for p in [Platform::Snes, Platform::Nes, Platform::Psx] {
        let face = solid(p);
        let (x, y, w, h) = rect_of(p);
        for (px, py) in [
            (x, y),
            (x + w - 1, y),
            (x, y + h - 1),
            (x + w - 1, y + h - 1),
        ] {
            let [r, g, b, a] = at(&face, px, py);
            assert_eq!(a, 255, "{p:?} {px},{py}");
            assert!(
                (r as i32 - MAGENTA[0] as i32).abs() < 120
                    && (g as i32 - MAGENTA[1] as i32).abs() < 120
                    && (b as i32 - MAGENTA[2] as i32).abs() < 120,
                "{p:?} the label does not fill its well at {px},{py}: {r},{g},{b}"
            );
        }
        let outside = [
            (x.checked_sub(1), Some(y)),
            (Some(x + w), Some(y)),
            (Some(x), y.checked_sub(1)),
            (Some(x), Some(y + h)),
        ];
        for (px, py) in outside.into_iter().filter_map(|(px, py)| Some((px?, py?))) {
            let [r, g, _, a] = at(&face, px, py);
            assert_eq!(a, 255, "{p:?} the well edge is solid");
            assert!(
                (r as i32 - MAGENTA[0] as i32).abs() > 30
                    || (g as i32 - MAGENTA[1] as i32).abs() > 60,
                "{p:?} the label bled past its rect at {px},{py}"
            );
        }
    }
}

#[test]
fn the_snes_outline_follows_the_model_not_its_bounding_box() {
    let face = solid(Platform::Snes);
    let (w, h) = (face.w, face.h);
    for (x, y) in [(0, 0), (0, h - 1), (w - 1, h - 1)] {
        assert!(at(&face, x, y)[3] < 128, "corner {x},{y} is filled");
    }
    assert_eq!(at(&face, w / 2, h / 2)[3], 255);
    assert!(
        at(&face, w / 2, h - 1)[3] > 128,
        "the curved bottom is lowest in the middle"
    );
    assert!(
        at(&face, w / 2, 0)[3] > 128,
        "the raised top is highest in the middle"
    );
}

#[test]
fn the_nes_cart_steps_in_at_the_bottom() {
    let face = solid(Platform::Nes);
    assert_eq!(
        at(&face, 0, 0)[3],
        255,
        "the shoulders reach the top corners"
    );
    assert_eq!(at(&face, 1, NES_CART_H / 2)[3], 255);
    assert_eq!(at(&face, 1, NES_CART_H - 8)[3], 0);
    assert_eq!(at(&face, 0, NES_CART_H - 1)[3], 0);
    assert_eq!(at(&face, NES_CART_W / 2, NES_CART_H - 8)[3], 255);
}

#[test]
fn the_disc_is_a_square_with_clear_corners_hole_and_hub() {
    let face = solid_disc();
    assert_eq!((face.w, face.h), (DISC_SIZE, DISC_SIZE));
    for (x, y) in [
        (0, 0),
        (DISC_SIZE - 1, 0),
        (0, DISC_SIZE - 1),
        (DISC_SIZE - 1, DISC_SIZE - 1),
    ] {
        assert_eq!(at(&face, x, y)[3], 0, "corner {x},{y}");
    }
    let c = DISC_SIZE / 2;
    for (x, y) in [(c, c), (c - 1, c), (c, c - 1), (c + 10, c + 10)] {
        assert_eq!(at(&face, x, y)[3], 0, "the hole is transparent at {x},{y}");
    }
    let hub = at(&face, c, c - 40);
    assert!(
        (1..255).contains(&hub[3]),
        "the hub is clear plastic, alpha {}",
        hub[3]
    );
    assert_eq!(at(&face, c, c - 100)[3], 255, "the printable ring is solid");
    assert!(at(&face, c, 1)[3] > 0, "the rim reaches the edge");
}

#[test]
fn the_disc_radii_nest() {
    const {
        assert!(DISC_HOLE_R < DISC_HUB_R);
        assert!(DISC_HUB_R <= DISC_PRINT_INNER_R);
        assert!(DISC_PRINT_INNER_R < DISC_PRINT_OUTER_R);
        assert!(DISC_PRINT_OUTER_R < DISC_OUTER_R);
        assert!(DISC_OUTER_R < DISC_SIZE as f32 / 2.0);
    };
    assert_eq!((DISC_LABEL_W, DISC_LABEL_H), (DISC_SIZE, DISC_SIZE));
}

#[test]
fn disc_art_shows_in_the_printable_ring_only() {
    let face = solid_disc();
    let mut ring = 0;
    for y in 0..DISC_SIZE {
        for x in 0..DISC_SIZE {
            let r = radius(x, y);
            let [pr, pg, pb, a] = at(&face, x, y);
            let magenta = a == 255 && [pr, pg, pb] == MAGENTA;
            if (DISC_PRINT_INNER_R + 6.0..DISC_PRINT_OUTER_R - 6.0).contains(&r) {
                ring += 1;
                assert!(
                    (pr as i32 - MAGENTA[0] as i32).abs() < 90 && a == 255,
                    "ring pixel {x},{y} is not label art: {pr},{pg},{pb},{a}"
                );
            } else if !(DISC_HUB_R..=DISC_OUTER_R).contains(&r) {
                assert!(!magenta, "label art leaked to {x},{y} at radius {r:.1}");
            }
        }
    }
    assert!(ring > 40_000);
}

#[test]
fn a_wide_label_is_covered_over_the_whole_disc_square() {
    let c = cart(Platform::Psx, "Wide");
    let (w, h) = label_size(&c);
    assert_eq!((w, h), (DISC_SIZE, DISC_SIZE));
    let stripes = art(w, h, |x, _| match x * 3 / w {
        0 => [0xff, 0x00, 0x00],
        1 => [0xff, 0xff, 0xff],
        _ => [0x00, 0x00, 0xff],
    });
    let face = disc_face_with(&c, Some(stripes));
    let mid = DISC_SIZE / 2;
    let [r, g, b, _] = at(&face, mid, mid - 100);
    assert!(
        r > 200 && g > 200 && b > 200,
        "centre of the art is {r},{g},{b}"
    );
    let [r, _, b, _] = at(&face, 40, mid);
    assert!(r > 200 && b < 60, "left of the art is {r},{b}");
    let [r, _, b, _] = at(&face, DISC_SIZE - 40, mid);
    assert!(b > 200 && r < 60, "right of the art is {r},{b}");
}

#[test]
fn a_label_of_the_wrong_aspect_is_cropped_not_squashed_on_the_carts() {
    for p in [Platform::Snes, Platform::Nes] {
        let c = cart(p, "Stripes");
        let (w, h) = label_size(&c);
        let (lx, ly, lw, lh) = rect_of(p);
        assert_eq!((w, h), (lw, lh));
        let bands = art(w, h, |_, y| match y * 3 / h {
            0 => [0xff, 0x00, 0x00],
            1 => [0xff, 0xff, 0xff],
            _ => [0x00, 0x00, 0xff],
        });
        let face = cart_face_with(&c, Some(bands));
        let [r, g, b, _] = at(&face, lx + lw / 2, ly + 2);
        assert!(r > 100 && g < 90 && b < 90, "{p:?} top is {r},{g},{b}");
        let [r, g, b, _] = at(&face, lx + lw / 2, ly + lh - 8);
        assert!(b > 150 && r < 100 && g < 100, "{p:?} bottom is {r},{g},{b}");
    }
}

#[test]
fn slot_ui_covers_a_non_square_png_into_the_label_box() {
    let (w, h) = (100, 300);
    let src = art(w, h, |_, y| match y {
        ..60 => [0xff, 0x00, 0x00],
        60..240 => [0xff, 0xff, 0xff],
        _ => [0x00, 0x00, 0xff],
    });
    for (lw, lh) in [
        (SNES_LABEL_W, SNES_LABEL_H),
        (NES_LABEL_W, NES_LABEL_H),
        (DISC_SIZE, DISC_SIZE),
    ] {
        let out = slot_ui::cover_bytes(&encode(&src, w, h), lw, lh).unwrap();
        assert!(
            out.chunks_exact(4).all(|p| p[..3] == [0xff, 0xff, 0xff]),
            "{lw}x{lh}"
        );
    }
}

fn encode(rgba: &[u8], w: u32, h: u32) -> Vec<u8> {
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(rgba).unwrap();
    out
}

#[test]
fn the_default_plastic_ignores_a_chosen_shell() {
    for p in [Platform::Snes, Platform::Nes, Platform::Psx] {
        let plain = cart(p, "Probe");
        let mut chosen = plain.clone();
        chosen.shell = Some(ShellChoice {
            outline: Outline::Rounded,
            colour: [0xc2, 0x33, 0x2e],
            finish: ShellFinish::Clear,
        });
        let (w, h) = label_size(&plain);
        let label = art(w, h, |_, _| MAGENTA);
        assert!(
            cart_face_with(&plain, Some(label.clone())).rgba
                == cart_face_with(&chosen, Some(label)).rgba,
            "{p:?} was tinted"
        );
        assert!(!slot_ui::is_clear(&chosen), "{p:?} was made clear");
    }
}

#[test]
fn an_unlabelled_game_is_lettered_inside_its_title_box_only() {
    for p in [Platform::Snes, Platform::Nes, Platform::Psx] {
        let c = cart(p, "Probe Quest");
        assert!(writes_by_hand(&c), "{p:?}");
        let face = cart_face_with(&c, None);
        let bare = bare_face(&c);
        assert_eq!((face.w, face.h), (bare.w, bare.h));
        let (tx, ty, tw, th) = rect_of(p);
        let mut inked = 0;
        for y in 0..face.h {
            for x in 0..face.w {
                let inside = (tx..tx + tw).contains(&x) && (ty..ty + th).contains(&y);
                match inside {
                    true => inked += usize::from(at(&face, x, y) != at(&bare, x, y)),
                    false => assert_eq!(at(&face, x, y), at(&bare, x, y), "{p:?} {x},{y}"),
                }
            }
        }
        assert!(inked > 300, "{p:?} wrote only {inked} pixels");
    }
}

#[test]
fn the_disc_title_box_stays_clear_of_the_hub() {
    let (x0, y0) = (DISC_TITLE_X as f32, DISC_TITLE_Y as f32);
    let bottom = y0 + DISC_TITLE_H as f32;
    assert!(
        DISC_CENTRE - bottom >= DISC_PRINT_INNER_R,
        "the hub cuts into the title box"
    );
    for (x, y) in [(x0, y0), (x0 + DISC_TITLE_W as f32, y0)] {
        let r = (x - DISC_CENTRE).hypot(y - DISC_CENTRE);
        assert!(
            r < DISC_OUTER_R + 10.0,
            "the title box corner {x},{y} is off the disc"
        );
    }
}

#[test]
fn the_heart_hangs_inside_each_shape() {
    for p in [Platform::Snes, Platform::Nes, Platform::Psx] {
        let c = cart(p, "Probe");
        let (fx, fy) = badge_corner(&c);
        let (w, h) = cart_box(p);
        let (x, y, lw, _) = rect_of(p);
        assert_eq!((fx * w as f32).round() as u32, x + lw, "{p:?}");
        assert_eq!((fy * h as f32).round() as u32, y, "{p:?}");
    }
}

#[test]
fn each_shadow_matches_its_silhouette() {
    let snes = snes_cart_shadow();
    assert_eq!((snes.w, snes.h), (SNES_CART_W, SNES_CART_H));
    assert!(at(&snes, 0, 0)[3] < 128, "the corner follows the outline");
    assert_eq!(at(&snes, SNES_CART_W / 2, SNES_CART_H / 2)[3], 255);
    let nes = nes_cart_shadow();
    assert_eq!((nes.w, nes.h), (NES_CART_W, NES_CART_H));
    assert_eq!(
        at(&nes, 0, NES_CART_H - 1)[3],
        0,
        "the lower corner is clear"
    );
    assert_eq!(at(&nes, NES_CART_W / 2, NES_CART_H / 2)[3], 255);
    let (cw, ch) = cart_box(Platform::Psx);
    let case = psx_case_shadow();
    assert_eq!((case.w, case.h), (cw, ch));
    assert_eq!(at(&case, cw / 2, ch / 2)[3], 255, "the case is solid");
}

#[test]
fn a_snes_cart_sits_on_the_gba_baseline_and_taller_shapes_are_centred() {
    let canvas = Canvas::of((720, 480));
    let gba = foot_y(canvas, CART_H as f32);
    assert_eq!(foot_y(canvas, SNES_CART_H as f32), gba);
    for h in [NES_CART_H, cart_box(Platform::Psx).1] {
        let top = rest_y(canvas, h as f32);
        assert!(top >= 0.0 && top + h as f32 <= canvas.h, "{h} does not fit");
        assert!(
            foot_y(canvas, h as f32) > gba,
            "{h} should sit lower than a GBA cart"
        );
    }
}

#[test]
fn the_snes_label_fills_its_panel_with_rounded_corners() {
    let face = solid(Platform::Snes);
    let (x, y, w, h) = rect_of(Platform::Snes);
    assert!(
        w > SNES_CART_W * 2 / 3 && h > SNES_CART_H * 2 / 5,
        "{w}x{h}"
    );
    let near = |px: [u8; 4]| (px[0] as i32 - MAGENTA[0] as i32).abs() < 40;
    assert!(near(at(&face, x + w / 2, y + h / 2)));
    assert!(near(at(&face, x + 12, y + 12)));
    assert!(!near(at(&face, x, y)), "the panel's corner is rounded off");
}
