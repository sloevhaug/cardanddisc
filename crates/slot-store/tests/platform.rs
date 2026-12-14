use slot_store::Platform;

#[cfg(not(feature = "nds"))]
#[test]
fn every_platform_has_a_directory() {
    let names: Vec<&str> = Platform::ALL.iter().map(|p| p.dir_name()).collect();
    assert_eq!(
        names,
        vec!["GBA", "GBAV", "GBC", "GB", "SNES", "NES", "PSX"]
    );
}

#[cfg(not(feature = "nds"))]
#[test]
fn every_platform_is_a_shelf_of_its_own() {
    assert_eq!(
        Platform::ALL,
        [
            Platform::Gba,
            Platform::Gbav,
            Platform::Gbc,
            Platform::Gb,
            Platform::Snes,
            Platform::Nes,
            Platform::Psx
        ]
    );
    for (i, p) in Platform::ALL.iter().enumerate() {
        assert!(
            !Platform::ALL[..i].contains(p),
            "{p:?} is named twice in the ring, so two shelves would hold one platform"
        );
    }
}

#[test]
fn each_platform_takes_only_its_own_extensions() {
    assert!(Platform::Gba.accepts(std::path::Path::new("Metroid Fusion.gba")));
    assert!(!Platform::Gba.accepts(std::path::Path::new("Tetris.gb")));
    assert!(Platform::Gb.accepts(std::path::Path::new("Tetris.gb")));
    assert!(Platform::Gb.accepts(std::path::Path::new("Tetris.gbc")));
    assert!(!Platform::Gb.accepts(std::path::Path::new("Metroid Fusion.gba")));
    assert!(Platform::Gba.accepts(std::path::Path::new("Shrek.GBA")));
    assert!(Platform::Gbav.accepts(std::path::Path::new("Shrek.gba")));
    assert!(!Platform::Gbav.accepts(std::path::Path::new("Tetris.gb")));
}

#[test]
fn gba_video_runs_on_gba_hardware() {
    assert_eq!(Platform::Gbav.hardware(), Platform::Gba);
    assert_eq!(Platform::Gbav.picture(), Platform::Gba.picture());
    for p in [Platform::Gba, Platform::Gb, Platform::Gbc] {
        assert_eq!(p.hardware(), p);
    }
}

#[cfg(feature = "nds")]
#[test]
fn nds_is_a_platform_with_its_own_folder() {
    use std::path::Path;
    assert_eq!(Platform::Nds.dir_name(), "NDS");
    assert_eq!(Platform::Nds.name(), "Nintendo DS");
    assert_eq!(Platform::Nds.picture(), (256, 192));
    assert_eq!(Platform::Nds.hardware(), Platform::Nds);
    assert!(Platform::Nds.accepts(Path::new("Mario Kart DS.NDS")));
    assert!(!Platform::Gba.accepts(Path::new("Mario Kart DS.nds")));
    assert!(!Platform::Nds.accepts(Path::new("Emerald.gba")));
    assert_eq!(
        Platform::ALL,
        [
            Platform::Nds,
            Platform::Gba,
            Platform::Gbav,
            Platform::Gbc,
            Platform::Gb,
            Platform::Snes,
            Platform::Nes,
            Platform::Psx
        ]
    );
}

#[cfg(not(feature = "nds"))]
#[test]
fn an_sp_build_has_no_nds_platform() {
    assert!(Platform::ALL.iter().all(|p| p.dir_name() != "NDS"));
}

#[test]
fn the_consoles_have_their_own_names_folders_and_pictures() {
    for (platform, name, dir, picture) in [
        (Platform::Snes, "Super Nintendo", "SNES", (256, 224)),
        (
            Platform::Nes,
            "Nintendo Entertainment System",
            "NES",
            (256, 240),
        ),
        (Platform::Psx, "PlayStation", "PSX", (320, 240)),
    ] {
        assert_eq!(platform.name(), name);
        assert_eq!(platform.dir_name(), dir);
        assert_eq!(platform.picture(), picture);
        assert_eq!(platform.hardware(), platform);
    }
}

#[test]
fn the_consoles_take_their_own_extensions() {
    use std::path::Path;
    assert!(Platform::Snes.accepts(Path::new("Super Metroid.SFC")));
    assert!(Platform::Snes.accepts(Path::new("Super Metroid.smc")));
    assert!(!Platform::Snes.accepts(Path::new("Super Metroid.nes")));
    assert!(Platform::Nes.accepts(Path::new("Metroid.nes")));
    assert!(!Platform::Nes.accepts(Path::new("Metroid.sfc")));
    for ext in ["chd", "cue", "pbp", "m3u", "CUE"] {
        assert!(Platform::Psx.accepts(Path::new(&format!("Crash.{ext}"))));
    }
    for ext in ["bin", "iso", "img", "gba"] {
        assert!(!Platform::Psx.accepts(Path::new(&format!("Crash.{ext}"))));
    }
    assert!(!Platform::Gba.accepts(Path::new("Crash.chd")));
}
