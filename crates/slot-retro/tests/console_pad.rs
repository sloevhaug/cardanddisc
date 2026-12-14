use slot_retro::{ButtonMask, MockCore, RetroCore};

#[test]
fn the_buttons_are_the_libretro_joypad_ids() {
    let ids = [
        (ButtonMask::B, 0),
        (ButtonMask::Y, 1),
        (ButtonMask::SELECT, 2),
        (ButtonMask::START, 3),
        (ButtonMask::UP, 4),
        (ButtonMask::DOWN, 5),
        (ButtonMask::LEFT, 6),
        (ButtonMask::RIGHT, 7),
        (ButtonMask::A, 8),
        (ButtonMask::X, 9),
        (ButtonMask::L, 10),
        (ButtonMask::R, 11),
        (ButtonMask::L2, 12),
        (ButtonMask::R2, 13),
    ];
    for (bit, id) in ids {
        assert_eq!(bit, 1 << id);
    }
}

#[test]
fn l2_and_r2_pass_through_turbo_untouched() {
    let held = ButtonMask::L2 | ButtonMask::R2 | ButtonMask::X;
    for f in 0..6 {
        let m = ButtonMask(held).turbo(f).0;
        assert_eq!(
            m & (ButtonMask::L2 | ButtonMask::R2),
            ButtonMask::L2 | ButtonMask::R2
        );
    }
}

#[test]
fn a_core_that_takes_xy_gets_the_triggers_too() {
    let held = ButtonMask::X | ButtonMask::Y | ButtonMask::L2 | ButtonMask::R2;
    assert_eq!(slot_retro::mask_for(true, ButtonMask(held), 0).0, held);
}

#[test]
fn a_core_reports_the_aspect_ratio_of_its_picture_unless_it_says_otherwise() {
    let core = MockCore::with_size(320, 240);

    assert_eq!(core.video_size(), (320, 240));
    assert_eq!(core.aspect_ratio(), 4.0 / 3.0);
}
