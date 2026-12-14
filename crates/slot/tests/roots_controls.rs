mod common;

use common::tmp_root_with_carts;
use slot::app::App;
use slot_store::{
    read_shortcuts, write_carousel, write_controls, write_shortcuts, Binding, CarouselAction,
    CarouselKeys, Controls, Device, GameButton, Shortcut, ShortcutKeys,
};
use slot_ui::QuickRow;

#[test]
fn a_saved_remap_is_used() {
    let d = tmp_root_with_carts(&["Emerald"]);
    let mut c = Controls::default();
    c.set_game(GameButton::A, Binding::plain(Device::B));
    write_controls(d.path(), &c).unwrap();
    let a = App::boot(d.path());
    assert_eq!(a.controls(), c);
}

#[test]
fn saved_shelf_keys_are_ignored() {
    let d = tmp_root_with_carts(&["Emerald"]);
    let mut k = CarouselKeys::default();
    k.set(CarouselAction::NextLetter, Binding::plain(Device::Y));
    write_carousel(d.path(), &k).unwrap();
    let a = App::boot(d.path());
    assert_eq!(a.carousel(), CarouselKeys::default());
}

#[test]
fn a_binding_for_a_deleted_shortcut_is_ignored() {
    let d = tmp_root_with_carts(&["Emerald"]);
    let mut s = ShortcutKeys::default();
    s.set(Shortcut::Screenshot, Binding::plain(Device::X));
    write_shortcuts(d.path(), &s).unwrap();
    let path = d.path().join("Config/shortcuts.txt");
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str("shader_next=a\nblue_light_up=b\n");
    std::fs::write(&path, text).unwrap();
    let read = read_shortcuts(d.path());
    assert_eq!(read.get(Shortcut::Screenshot), Binding::plain(Device::X));
    assert_eq!(read.get(Shortcut::BlueLightUp), Binding::plain(Device::B));
}

#[test]
fn the_controls_page_is_game_buttons_then_shortcuts() {
    let d = tmp_root_with_carts(&["Emerald"]);
    let a = App::boot(d.path());
    let hidden = a.hidden_rows();
    let shown: Vec<_> = QuickRow::CONTROL_PAGES
        .into_iter()
        .filter(|r| !hidden.contains(r))
        .collect();
    assert_eq!(shown, [QuickRow::ControlsInGame, QuickRow::Shortcuts]);
}

#[test]
fn no_shortcut_steps_a_removed_setting() {
    for s in Shortcut::ALL {
        let name = format!("{s:?}");
        assert!(!name.contains("Shader"), "{name}");
    }
}
