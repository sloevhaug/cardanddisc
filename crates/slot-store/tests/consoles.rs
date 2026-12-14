mod common;

use common::tmp_root;
use slot_store::{scan, Platform};

fn write(d: &tempfile::TempDir, rel: &str, body: &str) {
    let path = d.path().join("Games").join(rel);
    std::fs::create_dir_all(path.parent().expect("rom has a parent")).expect("create dir");
    std::fs::write(path, body).expect("write file");
}

fn stems(d: &tempfile::TempDir, platform: Platform) -> Vec<String> {
    scan(d.path())
        .unwrap()
        .into_iter()
        .filter(|c| c.platform == platform)
        .map(|c| c.stem)
        .collect()
}

#[test]
fn each_console_is_read_from_its_own_folder_and_extensions() {
    let d = tmp_root();
    write(&d, "SNES/Mario.sfc", "x");
    write(&d, "SNES/Zelda.smc", "x");
    write(&d, "SNES/Nope.nes", "x");
    write(&d, "NES/Contra.nes", "x");
    write(&d, "NES/Nope.sfc", "x");
    write(&d, "PSX/Crash.chd", "x");
    write(&d, "PSX/Spyro.cue", "x");
    write(&d, "PSX/Ridge.pbp", "x");
    assert_eq!(stems(&d, Platform::Snes), ["Mario", "Zelda"]);
    assert_eq!(stems(&d, Platform::Nes), ["Contra"]);
    assert_eq!(stems(&d, Platform::Psx), ["Crash", "Ridge", "Spyro"]);
}

#[test]
fn a_disc_image_track_is_never_a_game_of_its_own() {
    let d = tmp_root();
    write(&d, "PSX/Spyro.cue", "x");
    write(&d, "PSX/Spyro.bin", "x");
    write(&d, "PSX/Other.iso", "x");
    write(&d, "PSX/Other.img", "x");
    assert_eq!(stems(&d, Platform::Psx), ["Spyro"]);
}

#[test]
fn a_disc_listed_by_a_playlist_is_hidden_behind_the_playlist() {
    let d = tmp_root();
    write(
        &d,
        "PSX/FF7.m3u",
        "# discs\nFF7 (Disc 1).cue\n\nFF7 (Disc 2).chd\n",
    );
    write(&d, "PSX/FF7 (Disc 1).cue", "x");
    write(&d, "PSX/FF7 (Disc 2).chd", "x");
    write(&d, "PSX/Solo.cue", "x");
    assert_eq!(stems(&d, Platform::Psx), ["FF7", "Solo"]);
}
