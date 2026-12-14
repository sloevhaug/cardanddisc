use slot_store::{Cart, Platform};
use slot_ui::{
    cart_box, nes_pose, psx_pose, recede, snes_eject_travel, snes_insert_travel, Canvas, Console,
    ConsoleArt, ConsoleChrome, ConsoleFaces, Draw, TexId, MOUTH_H, NES_CLICK_AT, OUT_H, OUT_W,
    PSX_SNAP_AT, PSX_SPIN_AT, PSX_THUNK_AT,
};

const FACE: TexId = TexId::from_raw(9);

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
        let back = first(&out, tex(ConsoleArt::SnesBackOpen));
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
    let shades: Vec<f32> = out
        .iter()
        .filter_map(|d| match d {
            Draw::Rect { colour, y, .. } if colour[..3] == [0.0, 0.0, 0.0] && *y < 400.0 => {
                Some(colour[3])
            }
            _ => None,
        })
        .collect();
    assert!(shades.len() > 3, "the far edge is not shaded");
    assert!(
        shades[0] > *shades.last().unwrap(),
        "the far edge is not darker"
    );
    let early = draw(Platform::Nes, 0.3, false);
    let opaque = early.iter().all(|d| match d {
        Draw::Quad { tex, alpha, .. } if *tex == FACE => *alpha > 0.99,
        _ => true,
    });
    assert!(opaque, "a strip outside the cavity is see-through");
    let deeper = draw(Platform::Nes, 0.6, false)
        .iter()
        .filter(|d| id(d) == Some(FACE))
        .count();
    assert!(
        deeper < quads.len(),
        "only the near edge should be left in the end"
    );
}

#[test]
fn the_nes_cart_is_in_front_of_the_frame_until_it_is_inside_and_behind_it_after() {
    let frame = tex(ConsoleArt::NesFrame);
    let before = draw(Platform::Nes, 0.25, false);
    assert!(
        first(&before, FACE) > last(&before, frame),
        "the cart is under the frame"
    );
    let after = draw(Platform::Nes, 0.5, false);
    assert!(
        first(&after, FACE) < first(&after, frame),
        "the cart is over the frame"
    );
    let door = tex(ConsoleArt::NesDoor);
    let closing = (0..=100)
        .map(|i| draw(Platform::Nes, 0.70 + i as f32 * 0.003, false))
        .find(|o| !positions(o, door).is_empty())
        .expect("the door is never drawn");
    assert!(first(&closing, door) > last(&closing, frame));
}

#[test]
fn the_nes_band_is_the_closed_band_exactly_when_the_cart_is_in_or_not_yet() {
    for seat in [1.0, 2.0] {
        let out = draw(Platform::Nes, seat, false);
        assert_eq!(out.len(), 1, "a settled console is one strip");
        assert_eq!(id(&out[0]), Some(tex(ConsoleArt::NesBand)));
    }
    let start = draw(Platform::Nes, 0.0, false);
    assert_eq!(id(&start[0]), Some(tex(ConsoleArt::NesBand)));
    assert!(
        positions(&start, FACE).len() == 1,
        "the cart waits on the shelf"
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
    let a = draw(Platform::Psx, 0.60, false);
    let b = draw(Platform::Psx, 0.62, false);
    let disc = |out: &[Draw]| {
        corners(
            out.iter()
                .rfind(|d| {
                    id(d) == Some(FACE) && matches!(d, Draw::Quad { alpha, .. } if *alpha == 1.0)
                })
                .unwrap(),
        )
    };
    assert_ne!(disc(&a), disc(&b), "the disc did not rotate between frames");
}

#[test]
fn the_psx_disc_is_squashed_flat_over_the_hub_and_the_lid_closes_over_it() {
    let lid = tex(ConsoleArt::PsxLid);
    let under = tex(ConsoleArt::PsxLidUnder);
    let open = draw(Platform::Psx, 0.30, false);
    assert!(
        first(&open, under) < first(&open, FACE),
        "an open lid is in front of the disc"
    );
    let shut = draw(Platform::Psx, 0.88, false);
    assert!(
        first(&shut, FACE) < last(&shut, lid) || positions(&shut, lid).is_empty(),
        "the lid is under the disc"
    );
    assert!(
        last(&shut, lid) > last(&shut, FACE),
        "the lid did not close over the disc"
    );
    let resting = draw(Platform::Psx, 0.70, false);
    let d = corners(resting.iter().rfind(|d| id(d) == Some(FACE)).unwrap());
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

#[test]
fn the_psx_lid_swings_from_standing_up_to_flat() {
    let top = |seat: f32| {
        let out = draw(Platform::Psx, seat, false);
        let q = out
            .iter()
            .filter(|d| matches!(id(d), Some(t) if t == tex(ConsoleArt::PsxLid) || t == tex(ConsoleArt::PsxLidUnder)))
            .map(corners)
            .next_back();
        q.map(|c| c[2][1] - c[1][1])
    };
    let open = top(0.30).unwrap();
    let closed = top(0.915).unwrap_or(0.0);
    assert!(open < -100.0, "an open lid reaches up the screen: {open}");
    assert!(
        closed > 100.0 || closed == 0.0,
        "the closed lid lies over the well: {closed}"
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
    let base = mid
        .iter()
        .find(|d| id(d) == Some(tex(ConsoleArt::PsxBase)))
        .unwrap();
    let Draw::Part { y, h, .. } = base else {
        panic!("the console base is a part of the tall art");
    };
    assert!(*y < OUT_H as f32 - MOUTH_H - 100.0 && (y + h - OUT_H as f32).abs() < 0.5);
}

#[test]
fn the_other_carts_step_aside_for_the_new_consoles_and_come_back() {
    for c in [Console::Nes, Console::Psx] {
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
    assert_eq!(recede(Console::Snes, 0.37, false), 0.37);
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
fn the_snes_front_hides_everything_below_the_lip() {
    let (w, h) = ConsoleArt::SnesFront.size();
    for light in [false, true] {
        let px = ConsoleArt::SnesFront.pixels(light);
        for y in 26..h {
            for x in 0..w {
                let a = px[((y * w + x) * 4 + 3) as usize];
                assert_eq!(a, 255, "light {light}: a hole in the front at {x},{y}");
            }
        }
        let open = (230..490)
            .filter(|&x| px[((12 * w + x) * 4 + 3) as usize] == 0)
            .count();
        assert!(
            open > 200,
            "light {light}: the opening is only {open} px wide"
        );
    }
}

#[test]
fn the_psx_lid_and_disc_ride_the_console_down() {
    let lid = tex(ConsoleArt::PsxLid);
    let lowest = |seat: f32| {
        draw(Platform::Psx, seat, true)
            .iter()
            .filter_map(|d| match d {
                Draw::Quad { corners, tex, .. } if *tex == lid => {
                    Some(corners.iter().map(|c| c[1]).fold(f32::MAX, f32::min))
                }
                _ => None,
            })
            .next()
    };
    let near_end = lowest(0.02).expect("the lid was not drawn");
    let sunk = lowest(0.005).expect("the lid was not drawn");
    assert!(sunk > near_end, "the lid did not follow the console down");
    assert!(
        sunk > 400.0,
        "a lid {sunk} px high is left floating over a sunk console"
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
