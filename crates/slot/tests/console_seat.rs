mod common;

use slot::app::{App, Phase, EJECT_S, INSERT_S, SEATED_AT};
use slot::audio::Sfx;
use slot::seat_spec::{spec, SeatCue};
use slot_gfx::{Draw, TexId};
use slot_input::{Action, Btn};
use slot_store::{write_slot_state, Cart, Platform, SlotState};
use slot_ui::{Console, ConsoleArt, ConsoleFaces};

const DT: f32 = 1.0 / 60.0;
const EJECT_HOLD_S: f32 = 0.35;

fn consoles() -> [Platform; 3] {
    [Platform::Snes, Platform::Nes, Platform::Psx]
}

fn cart(platform: Platform, stem: &str) -> Cart {
    Cart {
        platform,
        stem: stem.to_string(),
        rom: format!(
            "Games/{}/{stem}.{}",
            platform.dir_name(),
            platform.extensions()[0]
        )
        .into(),
        label: None,
        code: String::new(),
        shell: None,
        title: stem.to_uppercase(),
        tags: Vec::new(),
    }
}

fn single(platform: Platform) -> App {
    App::new(vec![cart(platform, "Game"), cart(platform, "Zzz")])
}

fn frames(a: &mut App, n: usize) {
    for _ in 0..n {
        a.update(DT);
    }
}

fn faces() -> ConsoleFaces {
    ConsoleFaces::new(|art| {
        let at = ConsoleArt::ALL.iter().position(|a| *a == art).unwrap();
        TexId::from_raw(500 + at)
    })
}

fn heard_during(a: &mut App, until: impl Fn(&App) -> bool) -> Vec<(f32, Sfx)> {
    let mut out = Vec::new();
    let mut t = 0.0;
    while !until(a) && t < 5.0 {
        a.update(DT);
        t += DT;
        if let Some(s) = a.take_sfx() {
            out.push((t, s));
        }
    }
    out
}

fn expect_cues(heard: &[(f32, Sfx)], cues: &[SeatCue], offset: f32, what: &str) {
    assert_eq!(
        heard.len(),
        cues.len(),
        "{what}: heard {heard:?} for {cues:?}"
    );
    for (cue, (t, sfx)) in cues.iter().zip(heard) {
        let want = offset + cue.at - cue.sfx.lead();
        assert_eq!(*sfx, cue.sfx, "{what}");
        assert!(
            (t - want).abs() <= 2.0 * DT,
            "{what}: {sfx:?} sounded at {t:.3} s, wanted {want:.3} s"
        );
    }
}

#[test]
fn each_console_has_its_own_timing_and_the_handheld_keeps_the_old_one() {
    let h = *spec(Platform::Gba);
    assert_eq!(
        (h.seated_at, h.insert_s, h.eject_s),
        (SEATED_AT, INSERT_S, EJECT_S)
    );
    for p in [Platform::Gb, Platform::Gbc, Platform::Gbav] {
        assert_eq!(spec(p), spec(Platform::Gba), "{p:?}");
    }
    let total = |p| spec(p).insert_s;
    assert!((total(Platform::Gba) - 0.73).abs() < 1e-3);
    assert!(total(Platform::Snes) > 0.75 && total(Platform::Snes) < 0.9);
    assert!(total(Platform::Nes) > 1.1 && total(Platform::Nes) < 1.3);
    assert!(total(Platform::Psx) > 1.5 && total(Platform::Psx) < 1.7);
    assert!(
        total(Platform::Snes) < total(Platform::Nes) && total(Platform::Nes) < total(Platform::Psx)
    );
    for p in consoles() {
        let s = spec(p);
        assert!(s.seated_at < s.insert_s);
        for c in s.insert.iter().chain(s.eject) {
            assert!(
                c.at - c.sfx.lead() >= 0.0,
                "{p:?} {c:?} lands before the motion starts"
            );
        }
        assert!(
            s.insert.iter().all(|c| c.at <= s.seated_at + 1e-3),
            "{p:?} sounds after seating"
        );
    }
}

#[test]
fn the_cart_sounds_once_per_cue_on_the_exact_frame_going_in() {
    for p in consoles() {
        let mut a = single(p);
        a.apply(Action::Insert);
        a.on_core_ready();
        let spec = a.seat_spec();
        let heard = heard_during(&mut a, |a| matches!(a.phase(), Phase::Playing { .. }));
        expect_cues(&heard, spec.insert, 0.0, &format!("{p:?} going in"));
    }
}

#[test]
fn the_cart_sounds_once_per_cue_on_the_exact_frame_coming_out() {
    for p in consoles() {
        let mut a = single(p);
        a.apply(Action::Insert);
        a.on_core_ready();
        frames(&mut a, 200);
        a.take_sfx();
        let spec = a.seat_spec();
        a.apply(Action::Eject);
        let mut dark = 0.0;
        while a.screen_power() > 0.0 {
            a.update(DT);
            dark += DT;
        }
        let heard = heard_during(&mut a, |a| matches!(a.phase(), Phase::Shelf));
        expect_cues(
            &heard,
            spec.eject,
            EJECT_HOLD_S,
            &format!("{p:?} coming out"),
        );
        assert!(dark < 0.3, "{p:?}: the screen took {dark} s to go out");
    }
}

#[test]
fn the_cart_is_seated_on_the_spec_and_the_picture_follows() {
    for p in consoles() {
        let mut a = single(p);
        a.apply(Action::Insert);
        a.on_core_ready();
        let spec = a.seat_spec();
        let mut t = 0.0;
        while a.seat() < 1.0 {
            a.update(DT);
            t += DT;
        }
        assert!(
            (t - spec.seated_at).abs() <= 2.0 * DT,
            "{p:?}: seated at {t}"
        );
        while matches!(a.phase(), Phase::Inserting { .. }) {
            a.update(DT);
            t += DT;
        }
        assert!(
            (t - spec.insert_s).abs() <= 2.0 * DT,
            "{p:?}: playing at {t}"
        );
    }
}

#[test]
fn a_refused_cart_comes_back_out_to_the_shelf_on_every_console() {
    for p in consoles() {
        let mut a = single(p);
        a.apply(Action::Insert);
        frames(&mut a, 20);
        a.on_core_failed();
        let heard = heard_during(&mut a, |a| matches!(a.phase(), Phase::Shelf));
        assert!(matches!(a.phase(), Phase::Shelf), "{p:?}");
        assert!(heard.is_empty(), "{p:?} made a sound going back: {heard:?}");
        assert_eq!(a.seat(), 0.0);
    }
}

#[test]
fn ejecting_before_the_core_is_ready_goes_back_to_the_shelf_on_every_console() {
    for p in consoles() {
        let mut a = single(p);
        a.apply(Action::Insert);
        frames(&mut a, 30);
        a.apply(Action::Eject);
        heard_during(&mut a, |a| matches!(a.phase(), Phase::Shelf));
        assert!(matches!(a.phase(), Phase::Shelf), "{p:?}");
    }
}

#[test]
fn a_resumed_console_cart_is_in_without_a_show_or_a_sound() {
    for p in consoles() {
        let d = common::tmp_root_with_console_carts(p, &["Game", "Zzz"]);
        write_slot_state(
            d.path(),
            &SlotState {
                cart: Some("Game".into()),
                cart_platform: Some(p),
                clock_set: true,
                ..Default::default()
            },
        )
        .unwrap();
        let mut a = App::boot(d.path());
        assert_eq!(a.seat(), 1.0, "{p:?}");
        let mut heard = Vec::new();
        for _ in 0..120 {
            a.update(DT);
            heard.extend(a.take_sfx());
            assert_eq!(a.seat(), 1.0, "{p:?}");
        }
        assert_eq!(heard, Vec::new(), "{p:?}");
    }
}

fn mixed() -> App {
    let mut a = App::new(vec![
        cart(Platform::Gba, "Aaa"),
        cart(Platform::Gba, "Bbb"),
        cart(Platform::Gb, "Tetris"),
        cart(Platform::Gbc, "Chroma"),
        cart(Platform::Snes, "Super"),
        cart(Platform::Nes, "Mario"),
        cart(Platform::Psx, "Disc"),
    ]);
    a.set_console_faces(faces());
    frames(&mut a, 90);
    a
}

fn bands_in(a: &App) -> Vec<Console> {
    let f = faces();
    let mut out = Vec::new();
    a.draw(&mut out);
    let drawn = |t: TexId| {
        out.iter().any(|d| match d {
            Draw::Tex { tex, .. } | Draw::Part { tex, .. } | Draw::Quad { tex, .. } => *tex == t,
            _ => false,
        })
    };
    [Console::Snes, Console::Nes, Console::Psx]
        .into_iter()
        .filter(|c| drawn(f.band(*c).unwrap().0))
        .collect()
}

fn tap(a: &mut App, b: Btn) {
    common::through(a, b);
}

fn selected_console(a: &App) -> Console {
    Console::of(a.selected_cart().unwrap().platform)
}

#[test]
fn the_band_follows_the_selected_cart_across_a_mixed_shelf() {
    let mut a = mixed();
    let mut seen = Vec::new();
    for _ in 0..12 {
        let want = selected_console(&a);
        let got = bands_in(&a);
        match want {
            Console::Handheld => assert_eq!(got, vec![], "{:?}", a.selected_stem()),
            c => assert_eq!(got, vec![c], "{:?}", a.selected_stem()),
        }
        seen.push(want);
        tap(&mut a, Btn::Down);
        frames(&mut a, 60);
    }
    for c in [Console::Handheld, Console::Snes, Console::Nes, Console::Psx] {
        assert!(seen.contains(&c), "never selected {c:?}: {seen:?}");
    }
}

#[test]
fn the_band_swaps_during_the_slide_and_only_when_the_console_changes() {
    let mut a = mixed();
    let mut swaps = 0;
    for _ in 0..12 {
        let before = selected_console(&a);
        let old = bands_in(&a);
        tap(&mut a, Btn::Down);
        let mut during = Vec::new();
        for _ in 0..20 {
            a.update(DT);
            during.push(bands_in(&a));
        }
        let after = selected_console(&a);
        if before == after {
            assert!(
                during.iter().all(|b| *b == old),
                "{before:?}: the band moved for nothing: {during:?}"
            );
            continue;
        }
        swaps += 1;
        assert_eq!(*during.last().unwrap(), bands_in(&a));
        let first_new = during.iter().position(|b| *b != old);
        let first_new = first_new.expect("the new band never came");
        assert!(
            first_new > 2,
            "{before:?} to {after:?}: the swap did not wait for the old band to sink"
        );
        assert!(
            first_new <= 14,
            "{before:?} to {after:?}: the swap took {first_new} frames to start"
        );
        frames(&mut a, 60);
    }
    assert!(swaps >= 3, "only {swaps} swaps");
}

#[test]
fn the_handheld_draws_no_console_band() {
    let mut a = App::new(vec![cart(Platform::Gba, "Aaa"), cart(Platform::Gb, "Bbb")]);
    a.set_console_faces(faces());
    frames(&mut a, 60);
    assert_eq!(bands_in(&a), vec![]);
    a.apply(Action::Insert);
    a.on_core_ready();
    for _ in 0..60 {
        a.update(DT);
        assert_eq!(bands_in(&a), vec![]);
    }
}

const NEW: [Sfx; 9] = [
    Sfx::SnesInsert,
    Sfx::SnesEject,
    Sfx::NesSlide,
    Sfx::NesClick,
    Sfx::NesPop,
    Sfx::PsxSnap,
    Sfx::PsxSpin,
    Sfx::PsxSpinDown,
    Sfx::PsxThunk,
];

fn mono(s: Sfx) -> Vec<i16> {
    s.render(48_000).chunks_exact(2).map(|c| c[0]).collect()
}

#[test]
fn the_hits_in_the_new_clips_are_where_the_lead_says() {
    for s in [
        Sfx::SnesInsert,
        Sfx::SnesEject,
        Sfx::NesClick,
        Sfx::NesPop,
        Sfx::PsxSnap,
        Sfx::PsxThunk,
    ] {
        let at = mono(s)
            .iter()
            .enumerate()
            .max_by_key(|(_, v)| v.unsigned_abs())
            .map(|(i, _)| i as f32 / 48_000.0)
            .unwrap();
        assert!(
            (at - s.lead()).abs() < 0.008,
            "{s:?}: peak at {:.0} ms, lead says {:.0} ms",
            at * 1000.0,
            s.lead() * 1000.0
        );
    }
    assert_eq!(Sfx::NesSlide.lead(), 0.0);
    assert_eq!(Sfx::PsxSpin.lead(), 0.0);
}

#[test]
fn the_new_clips_do_not_clip_pop_or_drift_and_end_in_silence() {
    for s in NEW {
        let v = mono(s);
        let peak = v.iter().map(|x| x.unsigned_abs()).max().unwrap();
        assert!(peak > 3000 && peak < 32000, "{s:?}: peak {peak}");
        let mean = v.iter().map(|x| *x as f64).sum::<f64>() / v.len() as f64;
        assert!(mean.abs() < 30.0, "{s:?}: dc {mean}");
        let end = v[v.len() - 24..]
            .iter()
            .map(|x| x.unsigned_abs())
            .max()
            .unwrap();
        assert!(end < 40, "{s:?}: ends at {end}");
        assert!(v[0].unsigned_abs() < 400, "{s:?}: starts at {}", v[0]);
        let seconds = v.len() as f32 / 48_000.0;
        assert!(seconds > 0.2 && seconds < 0.8, "{s:?}: {seconds} s");
    }
}

#[test]
fn the_new_clips_are_all_different() {
    for (i, a) in NEW.iter().enumerate() {
        for b in &NEW[i + 1..] {
            assert_ne!(mono(*a), mono(*b), "{a:?} is {b:?}");
        }
    }
}
