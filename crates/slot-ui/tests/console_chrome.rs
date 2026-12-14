use slot_store::{Cart, Platform};
use slot_ui::{
    cart_box, nes_pose, psx_pose, recede, snes_eject_travel, snes_insert_travel, Canvas, Console,
    ConsoleArt, ConsoleChrome, ConsoleFaces, Draw, TexId, MOUTH_H, NES_CLICK_AT, OUT_H, OUT_W,
    PSX_SNAP_AT, PSX_SPIN_AT, PSX_THUNK_AT,
};

const FACE: TexId = TexId::from_raw(9);
const DISC: TexId = TexId::from_raw(10);

fn faces() -> ConsoleFaces {
    ConsoleFaces::new(|art| {
        let at = ConsoleArt::ALL.iter().position(|a| *a == art).unwrap();
        TexId::from_raw(500 + at)
    })
}

fn tex(art: ConsoleArt) -> TexId {
    faces().get(art)
}

fn cart(platform: Platform) -> Cart {
    Cart {
        platform,
        stem: "Game".into(),
        rom: "Games/Game.rom".into(),
        label: None,
        code: String::new(),
        shell: None,
        title: "GAME".into(),
        tags: Vec::new(),
    }
}

fn draw(platform: Platform, seat: f32, eject: bool) -> Vec<Draw> {
    let c = cart(platform);
    let faces = faces();
    let mut out = Vec::new();
    ConsoleChrome {
        cart: &c,
        face: Some(FACE),
        disc: Some(DISC),
        behind: [None, None],
        rest: (OUT_W - cart_box(platform).0) as f32 / 2.0,
        scale: 1.0,
        seat,
        eject,
        alert: None,
        dim: 0.0,
        screen: 0.0,
        game: false,
        over: true,
        faces: &faces,
        canvas: Canvas::FRAMED,
    }
    .draw(&mut out);
    out
}

fn id(d: &Draw) -> Option<TexId> {
    match d {
        Draw::Tex { tex, .. } | Draw::Part { tex, .. } | Draw::Quad { tex, .. } => Some(*tex),
        _ => None,
    }
}

fn positions(out: &[Draw], t: TexId) -> Vec<usize> {
    (0..out.len()).filter(|&i| id(&out[i]) == Some(t)).collect()
}

fn first(out: &[Draw], t: TexId) -> usize {
    *positions(out, t)
        .first()
        .unwrap_or_else(|| panic!("{t:?} was not drawn"))
}

fn last(out: &[Draw], t: TexId) -> usize {
    *positions(out, t)
        .last()
        .unwrap_or_else(|| panic!("{t:?} was not drawn"))
}

fn corners(d: &Draw) -> [[f32; 2]; 4] {
    match d {
        Draw::Quad { corners, .. } => *corners,
        other => panic!("not a quad: {other:?}"),
    }
}

fn spans(c: [[f32; 2]; 4]) -> ([f32; 2], f32, f32) {
    let top = c[1][0] - c[0][0];
    let bottom = c[2][0] - c[3][0];
    ([c[0][1], c[3][1]], top, bottom)
}

#[test]
fn every_console_maps_to_its_own_band() {
    assert_eq!(Console::of(Platform::Gba), Console::Handheld);
    assert_eq!(Console::of(Platform::Gbav), Console::Handheld);
    assert_eq!(Console::of(Platform::Gb), Console::Handheld);
    assert_eq!(Console::of(Platform::Gbc), Console::Handheld);
    assert_eq!(Console::of(Platform::Snes), Console::Snes);
    assert_eq!(Console::of(Platform::Nes), Console::Nes);
    assert_eq!(Console::of(Platform::Psx), Console::Psx);
    let f = faces();
    assert_eq!(f.band(Console::Handheld), None);
    assert_eq!(f.plugged(Console::Handheld), None);
    for c in [Console::Snes, Console::Nes, Console::Psx] {
        assert!(f.band(c).is_some() && f.plugged(c).is_some(), "{c:?}");
    }
}

#[test]
fn the_snes_cart_goes_between_the_back_and_the_front_and_the_flaps_are_under_it() {
    for seat in [0.3, 0.5, 0.7, 0.9] {
        let out = draw(Platform::Snes, seat, false);
        let back = first(&out, tex(ConsoleArt::SnesBody));
        let flaps = first(&out, tex(ConsoleArt::SnesFlaps));
        let cart = first(&out, FACE);
        let front = last(&out, tex(ConsoleArt::SnesFront));
        assert!(
            back < flaps && flaps < cart && cart < front,
            "at {seat}: back {back}, flaps {flaps}, cart {cart}, front {front}"
        );
    }
}

#[test]
fn the_snes_cart_keeps_the_models_proportions_and_shows_its_top_edge_above_the_face() {
    let out = draw(Platform::Snes, 0.5, false);
    let face = corners(&out[first(&out, FACE)]);
    let (_, top, bottom) = spans(face);
    let height = face[3][1] - face[0][1];
    let aspect = top / height;
    let seen = 156.0 / 93.7 / 30f32.to_radians().cos();
    assert!(
        (aspect - seen).abs() < 0.12,
        "the face is {aspect:.2}:1, the model seen from 30 degrees up is {seen:.2}:1"
    );
    assert!((top - bottom).abs() < top * 0.1);
    let edge_at = last(&out, tex(ConsoleArt::SnesCartTop));
    assert!(
        first(&out, FACE) < edge_at,
        "the edge is drawn after the face"
    );
    let edge = corners(&out[edge_at]);
    assert!(
        edge[0][1] < face[0][1] && (edge[2][1] - face[0][1]).abs() < 0.5,
        "the edge sits on the face's top edge and rises above it"
    );
}

#[test]
fn the_snes_pop_is_two_stage_and_settles_with_a_bounce() {
    let catch = 0.35;
    let at = |s: f32| snes_insert_travel(s, catch);
    assert!((at(0.0)).abs() < 1e-6 && (at(1.0) - 1.0).abs() < 1e-6);
    let lip = (0..=1000)
        .map(|i| i as f32 / 1000.0)
        .find(|&s| at(s) >= catch)
        .unwrap();
    let held = at(lip + 0.1) - at(lip);
    let pushed = at(0.85) - at(0.7);
    assert!(
        held < 0.06 && pushed > 0.1,
        "no resistance before the pop: held {held}, pushed {pushed}"
    );
    let peak = (0..=1000)
        .map(|i| at(i as f32 / 1000.0))
        .fold(0.0, f32::max);
    assert!(peak > 1.01 && peak < 1.06, "the cart bounced {peak}");
    let mut worst = 0.0f32;
    for i in 0..1000 {
        let step = (at((i + 1) as f32 / 1000.0) - at(i as f32 / 1000.0)).abs();
        worst = worst.max(step);
    }
    assert!(worst < 0.02, "the cart jumped {worst} in a thousandth");
}

#[test]
fn the_snes_eject_springs_up_past_the_lip_and_comes_back_down_a_little() {
    let catch = 0.35;
    let at = |e: f32| snes_eject_travel(1.0 - e, catch);
    assert!((at(0.0) - 1.0).abs() < 1e-6 && at(1.0).abs() < 1e-6);
    let highest_before_home = (0..=500)
        .map(|i| at(i as f32 / 1000.0))
        .fold(f32::MAX, f32::min);
    assert!(
        highest_before_home < catch - 0.08,
        "no throw: {highest_before_home}"
    );
    assert!(
        at(0.5) > highest_before_home + 0.03,
        "no settle after the throw"
    );
}

#[test]
fn the_nes_door_opens_first_then_the_cart_tilts_slides_and_the_tray_drops() {
    let first_moves = |f: fn(slot_ui::NesPose) -> f32| {
        (0..=1000)
            .map(|i| i as f32 / 1000.0)
            .find(|&s| f(nes_pose(s, false)) > 0.001)
            .unwrap()
    };
    let door = first_moves(|p| p.door);
    let rise = first_moves(|p| p.rise);
    let tilt = first_moves(|p| p.tilt);
    let slide = first_moves(|p| p.slide);
    let tray = first_moves(|p| p.tray);
    assert!(rise < door && door < tilt && tilt < slide && slide < tray);
    assert_eq!(nes_pose(NES_CLICK_AT - 0.001, false).slide, 1.0);
    assert!(nes_pose(0.0, false).rise == 0.0 && nes_pose(1.0, false).rise == 0.0);
    assert!(nes_pose(1.0, false).door == 0.0 && nes_pose(1.0, false).tray > 0.99);
}

#[test]
fn the_nes_tray_is_all_the_way_down_on_the_click_and_bounces_a_little() {
    let p = nes_pose(NES_CLICK_AT, false);
    assert!(
        (p.tray - 1.0).abs() < 0.01,
        "tray at {} on the click",
        p.tray
    );
    assert!(nes_pose(NES_CLICK_AT - 0.03, false).tray < 0.9);
    let rebound = (0..=100)
        .map(|i| nes_pose(NES_CLICK_AT + i as f32 * 0.001, false).tray)
        .fold(f32::MAX, f32::min);
    assert!(rebound < 0.96 && rebound > 0.7, "rebound {rebound}");
}

#[test]
fn the_nes_cart_lies_flat_foreshortened_and_slides_into_the_dark() {
    let out = draw(Platform::Nes, 0.45, false);
    let quads: Vec<_> = out
        .iter()
        .filter(|d| id(d) == Some(FACE))
        .map(corners)
        .collect();
    assert!(quads.len() > 3, "the cart is a stack of strips");
    let (_, top, bottom) = spans(quads[0]);
    let (_, ntop, nbottom) = spans(*quads.last().unwrap());
    assert!(top < nbottom && ntop <= nbottom + 0.5 && bottom > 0.0);
    assert!(
        top < 0.95 * nbottom,
        "the far edge ({top}) is not narrower than the near edge ({nbottom})"
    );
    let early = draw(Platform::Nes, 0.3, false);
    let opaque = early.iter().all(|d| match d {
        Draw::Quad { tex, alpha, .. } if *tex == FACE => *alpha > 0.99,
        _ => true,
    });
    assert!(opaque, "a strip outside the cavity is see-through");
}

#[test]
fn the_nes_cart_is_in_front_of_the_shell_until_it_is_inside_and_behind_it_after() {
    let shell = tex(ConsoleArt::NesShell);
    let before = draw(Platform::Nes, 0.25, false);
    assert!(
        first(&before, FACE) > last(&before, shell),
        "the cart is under the shell"
    );
    let after = draw(Platform::Nes, 0.5, false);
    assert!(
        first(&after, FACE) < first(&after, shell),
        "the cart is over the shell"
    );
    let door = tex(ConsoleArt::NesDoor);
    let closing = (0..=100)
        .map(|i| draw(Platform::Nes, 0.70 + i as f32 * 0.003, false))
        .find(|o| !positions(o, door).is_empty())
        .expect("the door is never drawn");
    assert!(first(&closing, door) > last(&closing, shell));
}

#[test]
fn the_nes_band_is_the_closed_band_exactly_when_the_cart_is_in_or_not_yet() {
    let band = tex(ConsoleArt::NesBand);
    for seat in [1.0, 2.0] {
        let out = draw(Platform::Nes, seat, false);
        assert!(
            out.iter().all(|d| id(d) == Some(band)),
            "a settled console is only the strip"
        );
    }
    let start = draw(Platform::Nes, 0.0, false);
    assert_eq!(id(&start[0]), Some(band));
    assert!(
        !positions(&start, FACE).is_empty()
            && positions(&start, tex(ConsoleArt::NesBody)).is_empty(),
        "the cart waits on the shelf over the bare strip"
    );
}

#[test]
fn the_psx_disc_spins_up_after_it_snaps_and_never_before() {
    assert_eq!(psx_pose(PSX_SPIN_AT - 0.01, false).speed, 0.0);
    assert_eq!(psx_pose(PSX_SNAP_AT, false).lower, 1.0);
    let mut last = psx_pose(PSX_SPIN_AT, false).turns;
    let mut speeds = Vec::new();
    for i in 1..=30 {
        let p = psx_pose(PSX_SPIN_AT + i as f32 * 0.01, false);
        assert!(p.turns > last, "the disc stopped turning");
        speeds.push(p.turns - last);
        last = p.turns;
    }
    assert!(speeds[8] > speeds[0] * 2.0, "the spin did not accelerate");
    let a = draw(Platform::Psx, 0.80, false);
    let b = draw(Platform::Psx, 0.82, false);
    let disc = |out: &[Draw]| {
        corners(
            out.iter()
                .rfind(|d| {
                    id(d) == Some(DISC) && matches!(d, Draw::Quad { alpha, .. } if *alpha == 1.0)
                })
                .unwrap(),
        )
    };
    assert_ne!(disc(&a), disc(&b), "the disc did not rotate between frames");
}

#[test]
fn the_psx_disc_is_squashed_flat_over_the_hub_and_the_lid_closes_over_it() {
    let lid = tex(ConsoleArt::PsxLid);
    let open = draw(Platform::Psx, 0.50, false);
    assert!(
        first(&open, lid) < first(&open, DISC),
        "an open lid is in front of the disc"
    );
    let shut = draw(Platform::Psx, 0.88, false);
    assert!(
        last(&shut, lid) > last(&shut, DISC),
        "the lid did not close over the disc"
    );
    let resting = draw(Platform::Psx, 0.72, false);
    let d = corners(resting.iter().rfind(|d| id(d) == Some(DISC)).unwrap());
    let extent = |axis: usize| {
        let v = d.map(|c| c[axis]);
        v.iter().cloned().fold(f32::MIN, f32::max) - v.iter().cloned().fold(f32::MAX, f32::min)
    };
    let (width, height) = (extent(0), extent(1));
    assert!(
        height < 0.65 * width,
        "the disc at {width}x{height} is not lying down"
    );
}

fn lid_frame(seat: f32) -> Option<f32> {
    let lid = tex(ConsoleArt::PsxLid);
    draw(Platform::Psx, seat, false)
        .iter()
        .find_map(|d| match d {
            Draw::Part { tex, uv, .. } if *tex == lid => Some(uv[1]),
            _ => None,
        })
}

#[test]
fn the_psx_lid_swings_from_open_to_closed_through_its_frames() {
    let open = lid_frame(0.50).expect("an open lid is drawn");
    let mid = lid_frame(0.84).expect("a closing lid is drawn");
    let closed = lid_frame(0.95).expect("a closed lid is drawn");
    assert!(
        open > mid && mid > closed,
        "the lid frames do not run open to closed: {open} {mid} {closed}"
    );
    assert!(
        psx_pose(PSX_THUNK_AT, false).lid == 0.0 && psx_pose(PSX_THUNK_AT - 0.1, false).lid > 0.1
    );
}

#[test]
fn the_psx_console_rises_from_and_sinks_back_into_the_band() {
    let band = tex(ConsoleArt::PsxBand);
    for seat in [0.0, 1.0] {
        let out = draw(Platform::Psx, seat, false);
        assert_eq!(id(&out[0]), Some(band), "at {seat}");
    }
    let mid = draw(Platform::Psx, 0.5, false);
    let body = mid
        .iter()
        .find(|d| id(d) == Some(tex(ConsoleArt::PsxBody)))
        .unwrap();
    let Draw::Part { y, h, .. } = body else {
        panic!("the console body is a part of the sprite sheet");
    };
    assert!(
        *y < OUT_H as f32 - MOUTH_H - 100.0 && *y + *h <= OUT_H as f32 + 0.5,
        "{y} {h}"
    );
}

#[test]
fn the_other_carts_step_aside_for_the_new_consoles_and_come_back() {
    for c in [Console::Snes, Console::Nes, Console::Psx] {
        assert_eq!(recede(c, 0.0, false), 0.0);
        assert_eq!(recede(c, 1.0, false), 1.0);
        assert_eq!(
            recede(c, 1.0, true),
            1.0,
            "{c:?} ejecting starts stepped aside"
        );
        assert_eq!(
            recede(c, 0.0, true),
            0.0,
            "{c:?} ejecting ends with the row back"
        );
        let mut was = 1.0;
        for i in (0..=100).rev() {
            let now = recede(c, i as f32 / 100.0, true);
            assert!(now <= was + 1e-6, "{c:?} the row stepped back out at {i}");
            was = now;
        }
        assert!(recede(c, 0.3, false) > 0.99, "{c:?} steps aside early");
    }
    assert_eq!(recede(Console::Handheld, 0.37, false), 0.37);
}

#[test]
fn a_refused_cart_is_the_insert_run_backwards_and_ends_on_the_shelf() {
    for p in [Platform::Snes, Platform::Nes, Platform::Psx] {
        let start = draw(p, 0.0, false);
        let c = cart(p);
        let rest = (OUT_W - cart_box(p).0) as f32 / 2.0;
        let rect = start
            .iter()
            .find_map(|d| match d {
                Draw::Tex { x, tex, w, .. } if *tex == FACE => Some((*x, *w)),
                Draw::Quad { corners, tex, .. } if *tex == FACE => {
                    Some((corners[0][0], corners[1][0] - corners[0][0]))
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("{p:?} drew no cart at seat 0"));
        assert!(
            c.platform == p && (rect.0 - rest).abs() < 40.0,
            "{p:?}: {rect:?} vs {rest}"
        );
    }
}

#[test]
fn the_snes_front_is_a_cut_out_with_an_opening_over_the_slot() {
    let (w, h) = ConsoleArt::SnesFront.size();
    for light in [false, true] {
        let px = ConsoleArt::SnesFront.pixels(light);
        let solid = (0..w * h)
            .filter(|i| px[(*i * 4 + 3) as usize] == 255)
            .count();
        let clear = (0..w * h)
            .filter(|i| px[(*i * 4 + 3) as usize] == 0)
            .count();
        assert!(
            solid > 1000 && clear > 1000,
            "light {light}: {solid} solid, {clear} clear"
        );
    }
}

#[test]
fn the_psx_lid_and_disc_ride_the_console_down() {
    let lid = tex(ConsoleArt::PsxLid);
    let lowest = |seat: f32| {
        draw(Platform::Psx, seat, true)
            .iter()
            .find_map(|d| match d {
                Draw::Part { y, h, tex, .. } if *tex == lid => Some(y + h),
                _ => None,
            })
    };
    let near_end = lowest(0.02).expect("the lid was not drawn");
    let sunk = lowest(0.005).expect("the lid was not drawn");
    assert!(sunk >= near_end, "the lid did not follow the console down");
    assert!(
        sunk <= OUT_H as f32 + 0.5,
        "a lid bottom at {sunk} sticks out under the canvas"
    );
}

#[test]
fn the_psx_disc_lands_on_the_shelf_the_right_way_up() {
    let end = psx_pose(0.0, true).turns;
    assert!(
        (end - end.round()).abs() < 1e-3,
        "the disc lands at {end} turns"
    );
    let before = psx_pose(0.01, true).turns;
    assert!(
        (end - before).abs() < 0.02,
        "the disc snaps {} turns at the end",
        end - before
    );
}

#[test]
fn the_psx_case_opens_its_cover_and_the_disc_comes_out_from_under_it() {
    let (tray, back) = (tex(ConsoleArt::PsxTray), tex(ConsoleArt::PsxCaseBack));
    let shut = draw(Platform::Psx, 0.0, false);
    assert!(
        positions(&shut, tray).is_empty() && positions(&shut, DISC).is_empty(),
        "a closed case shows neither tray nor disc"
    );
    let ajar = draw(Platform::Psx, 0.20, false);
    assert!(
        first(&ajar, tray) < first(&ajar, DISC) && last(&ajar, DISC) < last(&ajar, FACE),
        "the tray is under the disc and a part-open cover is over it"
    );
    assert!(
        positions(&ajar, back).is_empty(),
        "the cover is still outside-up"
    );
    let wide = draw(Platform::Psx, 0.34, false);
    assert!(
        !positions(&wide, back).is_empty() && last(&wide, back) < last(&wide, DISC),
        "an open cover shows its inside and the disc rises over it"
    );
    assert!(positions(&wide, FACE).is_empty());
    let gone = draw(Platform::Psx, 0.75, false);
    assert!(
        positions(&gone, tray).is_empty() && positions(&gone, back).is_empty(),
        "the case is gone once the disc is in the console"
    );
}

#[test]
fn the_psx_case_travels_to_the_hero_spot_and_back_on_a_refusal() {
    let x = |seat: f32, eject: bool| {
        corners(
            draw(Platform::Psx, seat, eject)
                .iter()
                .find(|d| id(d) == Some(FACE))
                .unwrap(),
        )[0][0]
    };
    assert!(
        x(0.12, false) != x(0.0, false),
        "the case never left the shelf"
    );
    assert!((x(0.0, true) - x(0.0, false)).abs() < 1e-3);
    let end = psx_pose(0.0, true);
    assert_eq!((end.hero, end.open, end.away), (0.0, 0.0, 0.0));
    let start = psx_pose(0.0, false);
    assert_eq!((start.hero, start.open, start.away), (0.0, 0.0, 0.0));
}
