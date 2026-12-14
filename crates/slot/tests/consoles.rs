mod common;

use common::{tmp_root_with_console_carts, StubSnapshot};
use slot::app::{App, Phase};
use slot::frames::Frames;
use slot::input::Pad;
use slot::video_mode::{picture_for, VideoMode, CONSOLE_ASPECT};
use slot_gfx::{game_layout, Sizing};
use slot_input::{Action, Btn};
use slot_retro::ButtonMask;
use slot_store::{write_slot_state, Controls, GbColors, Platform, Scale, SlotState, Stretch};

const CONSOLES: [Platform; 3] = [Platform::Snes, Platform::Nes, Platform::Psx];

fn playing(platform: Platform) -> (tempfile::TempDir, App) {
    let d = tmp_root_with_console_carts(platform, &["Game"]);
    write_slot_state(
        d.path(),
        &SlotState {
            cart: Some("Game".into()),
            cart_platform: Some(platform),
            clock_set: true,
            ..SlotState::default()
        },
    )
    .unwrap();
    let mut a = App::boot(d.path());
    a.set_panel((720, 480));
    a.set_snapshot(StubSnapshot::boxed());
    a.on_core_ready();
    for _ in 0..120 {
        a.update(1.0 / 60.0);
    }
    assert!(
        matches!(a.phase(), Phase::Playing { .. }),
        "{platform:?}: {:?}",
        a.phase()
    );
    assert_eq!(a.playing_platform(), platform);
    (d, a)
}

#[test]
fn each_console_launches_with_the_mock_core_and_shows_no_screen_effects() {
    for p in CONSOLES {
        let (_d, a) = playing(p);
        assert_eq!(a.screen_shader(), slot_store::Shader::Off, "{p:?}");
        assert!(
            a.in_game_hidden().contains(&slot_ui::QuickRow::Shader),
            "{p:?} offers the Shader row"
        );
    }
}

#[test]
fn only_the_playstation_gives_up_rewind() {
    for p in CONSOLES {
        let (_d, a) = playing(p);
        let psx = p == Platform::Psx;
        assert_eq!(a.may_rewind(), !psx, "{p:?}");
        assert_eq!(a.records_rewind(), !psx, "{p:?}");
        assert_eq!(a.triggers_go_to_the_game(), psx, "{p:?}");
    }
}

#[test]
fn a_console_picture_is_the_four_by_three_centre_of_the_panel() {
    for p in CONSOLES {
        let (sizing, rect) = picture_for(p, VideoMode::Actual, Scale::Fit, Stretch::Classic);
        assert_eq!(sizing, Sizing::Fit, "{p:?}");
        assert_eq!(rect, [0.0, 0.0, 1.0, 1.0], "{p:?}");
    }
    let l = game_layout((720, 480), CONSOLE_ASPECT, Sizing::Fit);
    assert_eq!(l.rect, [40.0, 0.0, 640.0, 480.0]);
}

#[test]
fn the_pad_passes_x_y_and_both_triggers_through() {
    let mut pad = Pad::default();
    let controls = Controls::default();
    for b in [Btn::X, Btn::Y, Btn::L2, Btn::R2] {
        pad.apply(Action::GbaDown(b));
    }
    let mask = pad.mask(&controls).0 | pad.triggers();
    for bit in [ButtonMask::X, ButtonMask::Y, ButtonMask::L2, ButtonMask::R2] {
        assert_ne!(mask & bit, 0, "bit {bit:#x} did not reach the core");
    }
    pad.clear();
    assert_eq!(pad.triggers(), 0);
}

#[test]
fn frames_keep_their_own_size_across_a_resolution_change() {
    let f = Frames::new(4);
    for (w, h) in [(320u32, 240u32), (256, 224), (512, 448)] {
        let mut buf = f.take_write();
        buf.clear();
        buf.resize((w * h * 4) as usize, 7);
        f.publish(buf, 0, (w, h));
        let got = f.latest().expect("frame");
        assert_eq!(got.size(), (w, h));
        assert_eq!(got.len(), (w * h * 4) as usize);
    }
}

#[test]
fn a_console_thumbnail_pillarboxes_the_picture_in_the_polaroid_frame() {
    let xrgb = vec![255u8; 320 * 240 * 4];
    let png = slot::thumb::sized_png(&xrgb, (320, 240)).expect("png");
    let mut reader = png::Decoder::new(std::io::Cursor::new(png))
        .read_info()
        .expect("decode");
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).expect("frame");
    assert_eq!((info.width, info.height), (360, 240));
    let px = |x: usize, y: usize| buf[(y * 360 + x) * 3];
    assert_eq!(px(5, 120), 0);
    assert_eq!(px(180, 120), 255);
    assert!(slot::thumb::sized_png(&xrgb[..16], (320, 240)).is_none());
}

#[test]
fn a_console_game_never_takes_a_gb_palette() {
    for p in CONSOLES {
        assert!(
            slot::core::palette_for(
                GbColors::Auto,
                p,
                std::path::Path::new("/nonexistent"),
                None
            )
            .is_none(),
            "{p:?}"
        );
    }
}
