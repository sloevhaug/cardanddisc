mod common;

use slot::app::{App, Phase};
use slot_gfx::{Draw, TexId};
use slot_input::{Action, Btn};
use slot_store::{Cart, Platform};

const FRAME: f32 = 1.0 / 60.0;

fn bare() -> App {
    let carts = [
        (Platform::Gba, "Aaa"),
        (Platform::Gba, "Bbb"),
        (Platform::Gba, "Ccc"),
        (Platform::Gb, "Tetris"),
        (Platform::Gb, "Wario"),
        (Platform::Gbc, "Chroma"),
        (Platform::Gbc, "Dino"),
        (Platform::Snes, "Super"),
        (Platform::Nes, "Mario"),
        (Platform::Psx, "Disc"),
    ];
    let a = App::new(
        carts
            .iter()
            .map(|(platform, stem)| Cart {
                platform: *platform,
                stem: (*stem).to_string(),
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
            })
            .collect(),
    );
    a
}

fn app() -> App {
    let mut a = bare();
    for shelf in 0..16 {
        for index in 0..8 {
            if a.face_cart(shelf, index).is_some() {
                a.set_cart_face(shelf, index, TexId::from_raw(1000 + shelf * 100 + index));
            }
        }
    }
    settle(&mut a);
    a
}

fn frames(a: &mut App, n: usize) {
    for _ in 0..n {
        a.update(FRAME);
    }
}

fn settle(a: &mut App) {
    frames(a, 90);
}

fn tap(a: &mut App, btn: Btn) {
    common::through(a, btn);
}

fn stem(a: &App) -> String {
    a.selected_stem().unwrap_or_default().to_string()
}

fn tour(a: &mut App, btn: Btn, n: usize) -> Vec<String> {
    (0..n)
        .map(|_| {
            tap(a, btn);
            settle(a);
            stem(a)
        })
        .collect()
}

fn rows(a: &App) -> Vec<(usize, f32)> {
    let mut out = Vec::new();
    a.draw(&mut Vec::new());
    let mut draws = Vec::new();
    a.draw(&mut draws);
    for d in &draws {
        let Draw::Tex { y, w, tex, .. } = d else {
            continue;
        };
        let id = format!("{tex:?}");
        let raw: usize = id
            .trim_start_matches("TexId(")
            .trim_end_matches(')')
            .parse()
            .unwrap_or(0);
        if raw < 1000 {
            continue;
        }
        let shelf = (raw - 1000) / 100;
        if *w > 300.0 {
            out.push((shelf, *y));
        }
    }
    out
}

fn rest(a: &App) -> f32 {
    let at = rows(a);
    assert_eq!(
        at.len(),
        1,
        "a settled shelf draws one selected cart: {at:?}"
    );
    at[0].1
}

fn resting(want: &str) -> f32 {
    let mut a = app();
    while stem(&a) != want {
        tap(&mut a, Btn::Down);
        settle(&mut a);
    }
    rest(&a)
}

fn shelf_of(a: &App, stem: &str) -> usize {
    (0..16)
        .find(|&s| (0..8).any(|i| a.face_cart(s, i).is_some_and(|c| c.stem == stem)))
        .expect("no shelf holds that cart")
}

fn y_of(rows: &[(usize, f32)], shelf: usize) -> Option<f32> {
    rows.iter().find(|(s, _)| *s == shelf).map(|(_, y)| *y)
}

#[test]
fn down_and_up_walk_the_shelves_in_order_and_wrap() {
    let mut a = app();
    let down = tour(&mut a, Btn::Down, 7);
    assert_eq!(
        down,
        ["Chroma", "Tetris", "Super", "Mario", "Disc", "Aaa", "Chroma"],
        "Down did not go shelf by shelf and wrap"
    );
    let up = tour(&mut a, Btn::Up, 2);
    assert_eq!(up, ["Aaa", "Disc"]);
    assert_eq!(tour(&mut a, Btn::Up, 1), ["Mario"]);
}

#[test]
fn the_letter_jump_lives_on_the_shoulders() {
    let mut a = app();
    tap(&mut a, Btn::R1);
    assert_eq!(stem(&a), "Bbb");
    assert!(!a.sliding(), "a letter jump slid the shelves");
    tap(&mut a, Btn::R1);
    assert_eq!(stem(&a), "Ccc");
    tap(&mut a, Btn::L1);
    assert_eq!(stem(&a), "Bbb");
    settle(&mut a);
    tap(&mut a, Btn::Down);
    assert_eq!(stem(&a), "Chroma", "a shoulder press switched shelves");
}

#[test]
fn both_rows_show_mid_slide_and_only_the_new_one_after() {
    let mut a = app();
    let home = rest(&a);
    tap(&mut a, Btn::Down);
    assert!(a.sliding());
    frames(&mut a, 9);
    let mid = rows(&a);
    let (old, new) = (
        y_of(&mid, shelf_of(&a, "Aaa")),
        y_of(&mid, shelf_of(&a, "Chroma")),
    );
    assert!(
        old.is_some() && new.is_some(),
        "both shelves should draw mid-slide: {mid:?}"
    );
    assert!(old.unwrap() < home, "the old row did not rise: {mid:?}");
    assert!(
        new.unwrap() > resting("Chroma"),
        "the new row did not come from below: {mid:?}"
    );
    frames(&mut a, 30);
    assert!(!a.sliding());
    let end = rows(&a);
    assert_eq!(end.len(), 1);
    assert_eq!(
        end[0].0,
        shelf_of(&a, "Chroma"),
        "the old shelf was still drawn after the slide"
    );
    assert_eq!(end[0].1, resting("Chroma"));
}

#[test]
fn up_slides_the_other_way() {
    let mut a = app();
    let home = rest(&a);
    tap(&mut a, Btn::Up);
    frames(&mut a, 9);
    let mid = rows(&a);
    let (old, new) = (
        y_of(&mid, shelf_of(&a, "Aaa")),
        y_of(&mid, shelf_of(&a, "Disc")),
    );
    assert!(old.unwrap() > home, "the old row did not sink: {mid:?}");
    assert!(
        new.unwrap() < resting("Disc"),
        "the new row did not come from above: {mid:?}"
    );
}

#[test]
fn the_slide_starts_and_ends_without_a_jump() {
    let mut a = app();
    let home = rest(&a);
    tap(&mut a, Btn::Down);
    let start = rows(&a);
    assert_eq!(
        y_of(&start, shelf_of(&a, "Aaa")),
        Some(home),
        "the old row moved on press"
    );
    let mut last = f32::MAX;
    for _ in 0..30 {
        a.update(FRAME);
        if let Some(y) = y_of(&rows(&a), shelf_of(&a, "Chroma")) {
            assert!(y <= last + 0.01, "the new row went backwards");
            last = y;
        }
    }
    assert_eq!(last, resting("Chroma"));
}

#[test]
fn pressing_again_mid_slide_reverses_without_a_jump() {
    let mut a = app();
    let home = rest(&a);
    tap(&mut a, Btn::Down);
    frames(&mut a, 9);
    let before = y_of(&rows(&a), shelf_of(&a, "Aaa")).unwrap();
    tap(&mut a, Btn::Up);
    assert_eq!(stem(&a), "Aaa");
    let after = y_of(&rows(&a), shelf_of(&a, "Aaa")).unwrap();
    assert!(
        (before - after).abs() < 0.5,
        "the old row jumped on the reversal: {before} -> {after}"
    );
    frames(&mut a, 30);
    assert!(!a.sliding());
    assert_eq!(rows(&a), vec![(shelf_of(&a, "Aaa"), home)]);
}

#[test]
fn pressing_down_twice_fast_lands_two_shelves_on() {
    let mut a = app();
    tap(&mut a, Btn::Down);
    frames(&mut a, 6);
    tap(&mut a, Btn::Down);
    assert_eq!(stem(&a), "Tetris");
    frames(&mut a, 6);
    let mid = rows(&a);
    assert!(mid.len() >= 2, "{mid:?}");
    frames(&mut a, 40);
    assert!(!a.sliding());
    assert_eq!(
        rows(&a).iter().map(|r| r.0).collect::<Vec<_>>(),
        vec![shelf_of(&a, "Tetris")]
    );
}

#[test]
fn left_and_right_act_on_the_incoming_shelf() {
    let mut a = app();
    tap(&mut a, Btn::Down);
    frames(&mut a, 6);
    tap(&mut a, Btn::Right);
    assert_eq!(stem(&a), "Dino");
}

#[test]
fn inserting_mid_slide_loads_the_new_shelfs_cart() {
    let mut a = app();
    tap(&mut a, Btn::Down);
    frames(&mut a, 6);
    a.apply(Action::Insert);
    assert!(!a.sliding());
    match a.phase() {
        Phase::Inserting { cart, .. } => assert_eq!(cart, "Chroma"),
        other => panic!("A mid-slide did not insert: {other:?}"),
    }
}

#[test]
fn every_row_in_flight_has_its_faces_wanted() {
    let mut a = bare();
    tap(&mut a, Btn::Down);
    frames(&mut a, 3);
    tap(&mut a, Btn::Down);
    let wanted: Vec<usize> = a.face_wants().iter().map(|w| w.shelf).collect();
    for stem in ["Aaa", "Chroma", "Tetris"] {
        assert!(
            wanted.contains(&shelf_of(&a, stem)),
            "the {stem} row is on screen with no face asked for"
        );
    }
}

#[test]
fn holding_down_switches_one_shelf_per_completed_slide() {
    let mut a = app();
    let t = a.now() + 1_000;
    a.apply_at(Action::GbaDown(Btn::Down), t);
    let mut last = stem(&a);
    let mut changes = vec![0];
    for ms in 1..=1_700u64 {
        a.tick_ms(t + ms);
        if stem(&a) != last {
            last = stem(&a);
            changes.push(ms);
        }
    }
    assert!(
        changes[1] >= 399,
        "it repeated before the delay: {changes:?}"
    );
    assert!(changes.len() >= 4, "{changes:?}");
    for pair in changes[1..].windows(2) {
        let gap = pair[1] - pair[0];
        assert!(
            (300..=420).contains(&gap),
            "the repeat came {gap} ms after the last: {changes:?}"
        );
    }
    a.apply_at(Action::GbaUp(Btn::Down), t + 1_701);
    let held_on = stem(&a);
    a.tick_ms(t + 4_000);
    assert_eq!(stem(&a), held_on, "it kept going after the release");
}

#[test]
fn holding_a_shoulder_repeats_the_letter_jump() {
    let mut a = app();
    let t = a.now() + 1_000;
    a.apply_at(Action::NextLetter, t);
    a.apply_at(Action::GbaDown(Btn::R1), t);
    assert_eq!(stem(&a), "Bbb");
    a.tick_ms(t + 399);
    assert_eq!(stem(&a), "Bbb", "it repeated before the delay");
    a.tick_ms(t + 400);
    assert_eq!(stem(&a), "Ccc");
    assert!(!a.sliding(), "the letter jump slid the shelves");
    a.apply_at(Action::GbaUp(Btn::R1), t + 450);
    a.tick_ms(t + 3_000);
    assert_eq!(stem(&a), "Ccc", "it kept going after the release");
}
