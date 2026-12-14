use slot_gfx::{Canvas, Draw, TexId};
use slot_store::{Cart, Platform};

use crate::bitmaps::{
    ConsoleArt, NES_DOOR_H, NES_DOOR_W, NES_TALL_H, PSX_LID_W, PSX_SHADOW_H, PSX_SHADOW_W,
    PSX_TALL_H, SLOT_W,
};
use crate::cart::{cart_box, label_colour, label_text, seated_box, DISC_SIZE};
use crate::icon::icon_box;
use crate::shelf::foot_y;
use crate::slot_chrome::{band_y, ease, strip, ALERT_PX, MOUTH_H};

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Console {
    Handheld,
    Snes,
    Nes,
    Psx,
}

impl Console {
    pub fn of(platform: Platform) -> Console {
        match platform {
            Platform::Gba | Platform::Gbav | Platform::Gb | Platform::Gbc => Console::Handheld,
            #[cfg(feature = "nds")]
            Platform::Nds => Console::Handheld,
            Platform::Snes => Console::Snes,
            Platform::Nes => Console::Nes,
            Platform::Psx => Console::Psx,
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub struct ConsoleFaces {
    tex: [TexId; ConsoleArt::ALL.len()],
}

impl ConsoleFaces {
    pub fn new(mut face: impl FnMut(ConsoleArt) -> TexId) -> Self {
        ConsoleFaces {
            tex: ConsoleArt::ALL.map(&mut face),
        }
    }

    pub fn get(&self, art: ConsoleArt) -> TexId {
        let at = ConsoleArt::ALL.iter().position(|a| *a == art);
        self.tex[at.unwrap_or(0)]
    }

    pub fn band(&self, console: Console) -> Option<(TexId, TexId)> {
        match console {
            Console::Handheld => None,
            Console::Snes => Some((
                self.get(ConsoleArt::SnesBack),
                self.get(ConsoleArt::SnesFront),
            )),
            Console::Nes => Some((self.get(ConsoleArt::NesBand), self.get(ConsoleArt::Clear))),
            Console::Psx => Some((self.get(ConsoleArt::PsxBand), self.get(ConsoleArt::Clear))),
        }
    }

    pub fn plugged(&self, console: Console) -> Option<TexId> {
        match console {
            Console::Handheld => None,
            Console::Snes => Some(self.get(ConsoleArt::SnesPlugged)),
            Console::Nes => Some(self.get(ConsoleArt::NesBand)),
            Console::Psx => Some(self.get(ConsoleArt::PsxBand)),
        }
    }
}

pub fn span(s: f32, from: f32, to: f32) -> f32 {
    ((s - from) / (to - from)).clamp(0.0, 1.0)
}

fn ease_in(u: f32) -> f32 {
    u * u * u
}

fn ease_out(u: f32) -> f32 {
    let v = 1.0 - u;
    1.0 - v * v * v
}

fn lerp(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}

fn smooth(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// How far the other carts on the shelf have stepped aside.
pub fn recede(console: Console, seat: f32, eject: bool) -> f32 {
    let seat = seat.clamp(0.0, 1.0);
    match (console, eject) {
        (Console::Handheld | Console::Snes, _) => seat,
        (Console::Nes | Console::Psx, false) => ease(span(seat, 0.0, 0.3)),
        (Console::Nes | Console::Psx, true) => 1.0 - ease(span(1.0 - seat, 0.45, 0.85)),
    }
}

const SNES_SLOT_X: f32 = 222.0;
const SNES_FLAP_Y: f32 = 7.0;
const SNES_FLAP_W: f32 = 138.0;
const SNES_FLAP_H: f32 = 14.0;
const SNES_FLAP_SAG: f32 = 10.0;
const SNES_FLAP_FOLD: f32 = 0.5;
const SNES_CATCH_IN: f32 = 0.44;
const SNES_CATCH_OUT: f32 = 0.60;
const SNES_RESIST: f32 = 0.06;
const SNES_BOUNCE: f32 = 0.03;
const SNES_BOTTOM_AT: f32 = 0.7;
pub const SNES_THUD_AT: f32 = SNES_CATCH_OUT + (1.0 - SNES_CATCH_OUT) * SNES_BOTTOM_AT;

/// Where along the cart's way into the slot it is: 1 is seated, past 1 is the rebound.
pub fn snes_insert_travel(seat: f32, catch: f32) -> f32 {
    if seat < SNES_CATCH_IN {
        catch * ease(seat / SNES_CATCH_IN)
    } else if seat < SNES_CATCH_OUT {
        catch + SNES_RESIST * ease(span(seat, SNES_CATCH_IN, SNES_CATCH_OUT))
    } else {
        let u = span(seat, SNES_CATCH_OUT, 1.0);
        let caught = catch + SNES_RESIST;
        if u < SNES_BOTTOM_AT {
            lerp(caught, 1.0 + SNES_BOUNCE, ease_in(u / SNES_BOTTOM_AT))
        } else {
            1.0 + SNES_BOUNCE * (1.0 - ease_out(span(u, SNES_BOTTOM_AT, 1.0)))
        }
    }
}

/// The spring throws the cart up past the lip, it drops back a little, then glides home.
pub fn snes_eject_travel(seat: f32, catch: f32) -> f32 {
    let e = 1.0 - seat;
    let thrown = catch - 0.10;
    let settled = catch - 0.04;
    if e < 0.35 {
        lerp(1.0, thrown, ease_out(e / 0.35))
    } else if e < 0.5 {
        lerp(thrown, settled, ease(span(e, 0.35, 0.5)))
    } else {
        lerp(settled, 0.0, ease(span(e, 0.5, 1.0)))
    }
}

const NES_RISE: f32 = (NES_TALL_H - MOUTH_H as u32) as f32;
const NES_DOOR_X: f32 = 200.0;
const NES_DOOR_Y: f32 = 22.0;
const NES_TRAY_X: f32 = 214.0;
const NES_TRAY_W: f32 = 292.0;
const NES_TRAY_Y: f32 = 108.0;
const NES_TRAY_H: f32 = 13.0;
const NES_TRAY_DROP: f32 = 12.0;
const NES_FLAT_DEPTH: f32 = 62.0;
const NES_FLAT_W: f32 = 240.0;
const NES_STRIPS: usize = 14;
const NES_FAR_SHADE: f32 = 0.45;
const NES_DOOR_OPEN_DEG: f32 = 84.0;

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct NesPose {
    pub rise: f32,
    pub door: f32,
    pub tilt: f32,
    pub slide: f32,
    pub tray: f32,
}

pub const NES_SLIDE_AT: f32 = 0.40;
pub const NES_CLICK_AT: f32 = 0.65;
pub const NES_EJECT_CLICK_AT: f32 = 0.30;
pub const NES_EJECT_SLIDE_AT: f32 = 0.34;

pub fn nes_pose(seat: f32, eject: bool) -> NesPose {
    let s = seat.clamp(0.0, 1.0);
    if eject {
        let e = 1.0 - s;
        let pop = span(e, 0.26, NES_EJECT_CLICK_AT + 0.04);
        let tray = if e < 0.26 {
            1.0
        } else if e < NES_EJECT_CLICK_AT + 0.04 {
            1.0 - 1.25 * ease_out(pop)
        } else {
            let u = span(e, NES_EJECT_CLICK_AT + 0.04, 0.46);
            -0.25 * (1.0 - ease(u))
        };
        return NesPose {
            rise: ease_out(span(e, 0.0, 0.22)) * (1.0 - ease(span(e, 0.86, 1.0))),
            door: ease(span(e, 0.02, 0.22)) * (1.0 - ease_in(span(e, 0.74, 0.86))),
            tilt: ease(1.0 - span(e, 0.56, 0.88)),
            slide: ease(1.0 - span(e, 0.34, 0.56)),
            tray,
        };
    }
    let landed = span(s, NES_CLICK_AT, 0.74);
    let tray = if s < NES_CLICK_AT {
        ease_in(span(s, 0.615, NES_CLICK_AT))
    } else {
        1.0 - 0.22 * (1.0 - landed) * (std::f32::consts::PI * landed).sin()
    };
    NesPose {
        rise: ease_out(span(s, 0.0, 0.22)) * (1.0 - ease(span(s, 0.86, 1.0))),
        door: ease(span(s, 0.04, 0.22)) * (1.0 - ease_in(span(s, 0.76, 0.88))),
        tilt: ease(span(s, 0.10, 0.40)),
        slide: ease(span(s, 0.40, 0.60)),
        tray,
    }
}

const PSX_RISE: f32 = (PSX_TALL_H - MOUTH_H as u32) as f32;
const PSX_HUB_Y: f32 = -50.0;
const PSX_HOVER: f32 = 78.0;
const PSX_LID_X: f32 = 182.0;
const PSX_LID_BACK: f32 = -142.0;
const PSX_LID_OPEN_DEG: f32 = 78.0;
const PSX_VIEW_DEG: f32 = 30.0;
const PSX_LID_DEPTH: f32 = 360.0;
const PSX_DISC_HOVER: f32 = 0.97;
const PSX_DISC_SEATED: f32 = 0.90;
const PSX_SPIN_TURNS: f32 = 8.1;
const PSX_SPIN_RAMP: f32 = 0.2;
const PSX_EJECT_TURNS: f32 = 6.0;

pub const PSX_SNAP_AT: f32 = 0.50;
pub const PSX_SPIN_AT: f32 = 0.54;
pub const PSX_THUNK_AT: f32 = 0.90;
pub const PSX_EJECT_LIFT_AT: f32 = 0.42;
pub const PSX_EJECT_SPIN_AT: f32 = 0.12;
pub const PSX_EJECT_THUNK_AT: f32 = 0.90;

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct PsxPose {
    pub rise: f32,
    pub lid: f32,
    pub fly: f32,
    pub lower: f32,
    pub press: f32,
    pub turns: f32,
    pub speed: f32,
}

fn spun_up(s: f32) -> (f32, f32) {
    let u = span(s, PSX_SPIN_AT, PSX_SPIN_AT + PSX_SPIN_RAMP);
    let cruise = (s - PSX_SPIN_AT - PSX_SPIN_RAMP).max(0.0);
    let turns = PSX_SPIN_TURNS * (PSX_SPIN_RAMP * u * u / 2.0 + cruise);
    (turns, u)
}

fn travelled_at(from: f32, to: f32, e: f32) -> f32 {
    let u = span(e, from, to);
    match e < to {
        true => e - (to - from) * (u.powi(6) - 3.0 * u.powi(5) + 2.5 * u.powi(4)),
        false => to - 0.5 * (to - from),
    }
}

pub fn psx_pose(seat: f32, eject: bool) -> PsxPose {
    let s = seat.clamp(0.0, 1.0);
    if eject {
        let e = 1.0 - s;
        let (from, to) = (PSX_EJECT_SPIN_AT, PSX_EJECT_LIFT_AT);
        let slow = 1.0 - ease(span(e, from, to));
        let travelled = travelled_at(from, to, e);
        let rest = PSX_EJECT_TURNS * travelled_at(from, to, to);
        let squared = (rest.ceil() - rest) * ease(span(e, to, 0.86));
        return PsxPose {
            rise: ease_out(span(e, 0.0, 0.20)) * (1.0 - ease(span(e, 0.90, 1.0))),
            lid: ease(span(e, 0.02, 0.20)) * (1.0 - ease_in(span(e, 0.76, PSX_EJECT_THUNK_AT))),
            fly: ease(1.0 - span(e, 0.52, 0.86)),
            lower: 1.0 - ease_out(span(e, PSX_EJECT_LIFT_AT, 0.52)),
            press: 0.0,
            turns: PSX_EJECT_TURNS * travelled + squared,
            speed: slow,
        };
    }
    let (turns, u) = spun_up(s);
    let landed = span(s, PSX_SNAP_AT, 0.58);
    PsxPose {
        rise: ease_out(span(s, 0.0, 0.20)) * (1.0 - ease(span(s, 0.90, 1.0))),
        lid: ease(span(s, 0.0, 0.18)) * (1.0 - ease_in(span(s, 0.72, PSX_THUNK_AT))),
        fly: ease(span(s, 0.16, 0.38)),
        lower: ease_in(span(s, 0.38, PSX_SNAP_AT)),
        press: (std::f32::consts::PI * landed).sin() * (1.0 - landed),
        turns,
        speed: ease(u),
    }
}

pub struct ConsoleChrome<'a> {
    pub cart: &'a Cart,
    pub face: Option<TexId>,
    pub behind: [Option<TexId>; 2],
    pub rest: f32,
    pub scale: f32,
    pub seat: f32,
    pub eject: bool,
    pub alert: Option<(TexId, f32)>,
    pub dim: f32,
    pub screen: f32,
    pub game: bool,
    pub over: bool,
    pub faces: &'a ConsoleFaces,
    pub canvas: Canvas,
}

#[derive(Copy, Clone)]
enum Shape {
    Flat([f32; 4]),
    Strips {
        far: [[f32; 2]; 2],
        near: [[f32; 2]; 2],
        reveal: f32,
        flat: f32,
    },
    Quad([[f32; 2]; 4]),
}

impl ConsoleChrome<'_> {
    pub fn draw(&self, out: &mut Vec<Draw>) {
        let canvas = self.canvas;
        let dim = self.dim.clamp(0.0, 1.0);
        if dim > 0.0 {
            out.push(Draw::Rect {
                x: 0.0,
                y: 0.0,
                w: canvas.w,
                h: canvas.h,
                colour: [0.0, 0.0, 0.0, dim],
            });
        }
        let chrome = 1.0 - self.screen.clamp(0.0, 1.0);
        let opening = self.screen > 0.0;
        let held = opening && !self.over;
        let slot_alpha = if held { 1.0 } else { chrome };
        if self.game && opening && self.over {
            out.push(Draw::Game);
        }
        match Console::of(self.cart.platform) {
            Console::Handheld => {}
            Console::Snes => self.snes(slot_alpha, chrome, held, out),
            Console::Nes => self.nes(slot_alpha, out),
            Console::Psx => self.psx(slot_alpha, out),
        }
        if self.game && opening && !self.over {
            out.push(Draw::Game);
        }
    }

    fn x0(&self) -> f32 {
        self.canvas.centred(SLOT_W as f32)
    }

    fn start(&self) -> ([f32; 2], f32, f32, f32) {
        let (cw, ch) = cart_box(self.cart.platform);
        let (cw, ch) = (cw as f32, ch as f32);
        let scale = self.scale.clamp(0.0, 1.0);
        let (w, h) = (cw * scale, ch * scale);
        let foot = foot_y(self.canvas, ch);
        ([self.rest + w / 2.0, foot - h / 2.0], w, h, foot)
    }

    fn layers(&self, shape: Shape, alpha: f32, out: &mut Vec<Draw>) {
        let faces = self.behind.into_iter().flatten().chain(self.face);
        let mut any = false;
        for tex in faces {
            any = true;
            push_shape(shape, tex, alpha, out);
        }
        if !any {
            let c = label_colour(&label_text(self.cart));
            let bounds = shape_bounds(shape);
            out.push(Draw::Rect {
                x: bounds[0],
                y: bounds[1],
                w: bounds[2],
                h: bounds[3],
                colour: [
                    c[0] as f32 / 255.0,
                    c[1] as f32 / 255.0,
                    c[2] as f32 / 255.0,
                    alpha,
                ],
            });
        }
    }

    fn alert_on(&self, shape: Shape, out: &mut Vec<Draw>) {
        let Some((tex, alpha)) = self.alert else {
            return;
        };
        let [x, y, w, h] = shape_bounds(shape);
        let (iw, ih) = icon_box(ALERT_PX);
        let (iw, ih) = (iw as f32, ih as f32);
        out.push(Draw::Tex {
            x: x + (w - iw) / 2.0,
            y: y + (h - ih) / 2.0,
            w: iw,
            h: ih,
            tex,
            alpha,
        });
    }

    fn snes(&self, slot_alpha: f32, chrome: f32, held: bool, out: &mut Vec<Draw>) {
        let canvas = self.canvas;
        let seat = self.seat.clamp(0.0, 1.0);
        let f = self.faces;
        let (ax, band) = (self.x0(), band_y(canvas));
        strip(canvas, f.get(ConsoleArt::SnesBackOpen), slot_alpha, out);

        let (centre, w0, h0, foot0) = self.start();
        let (sw, sh) = seated_box(self.cart.platform);
        let (sw, sh) = (sw as f32, sh as f32);
        let seated_foot = band + 2.0 + sh;
        let catch = (band - foot0) / (seated_foot - foot0);
        let travel = match self.eject {
            true => snes_eject_travel(seat, catch),
            false => snes_insert_travel(seat, catch),
        };
        let k = (travel / catch).clamp(0.0, 1.0);
        let (cw, chh) = (lerp(w0, sw, k), lerp(h0, sh, k));
        let x = centre[0] + (canvas.w / 2.0 - centre[0]) * k - cw / 2.0;
        let y = foot0 + (seated_foot - foot0) * travel - chh;

        let push = smooth((y + chh - (band - 6.0)) / 22.0);
        self.flaps(ax, band, push, slot_alpha, out);

        let cart_alpha = if seat >= 1.0 && !held { chrome } else { 1.0 };
        let shape = Shape::Flat([x, y, cw, chh]);
        self.layers(shape, cart_alpha, out);
        self.alert_on(shape, out);
        let front = if self.over { chrome } else { slot_alpha };
        strip(canvas, f.get(ConsoleArt::SnesFront), front, out);
    }

    fn flaps(&self, ax: f32, band: f32, push: f32, alpha: f32, out: &mut Vec<Draw>) {
        let tex = self.faces.get(ConsoleArt::SnesFlaps);
        let (x, y) = (ax + SNES_SLOT_X, band + SNES_FLAP_Y);
        let sag = push * SNES_FLAP_SAG;
        let half = (SNES_FLAP_W - 1.0) * (1.0 - SNES_FLAP_FOLD * push);
        let seam = 276.0;
        out.push(Draw::Quad {
            corners: [
                [x, y],
                [x + half, y + sag],
                [x + half, y + sag + SNES_FLAP_H],
                [x, y + SNES_FLAP_H],
            ],
            tex,
            uv: [0.0, 0.0, 137.0 / seam, 1.0],
            alpha,
        });
        let r = x + seam;
        out.push(Draw::Quad {
            corners: [
                [r - half, y + sag],
                [r, y],
                [r, y + SNES_FLAP_H],
                [r - half, y + sag + SNES_FLAP_H],
            ],
            tex,
            uv: [139.0 / seam, 0.0, 137.0 / seam, 1.0],
            alpha,
        });
    }

    fn nes(&self, alpha: f32, out: &mut Vec<Draw>) {
        let canvas = self.canvas;
        let f = self.faces;
        let pose = nes_pose(self.seat, self.eject);
        let shut = pose.rise <= 0.0 && pose.door <= 0.0;
        let settled = self.seat >= 1.0;
        if settled {
            strip(canvas, f.get(ConsoleArt::NesBand), alpha, out);
            return;
        }
        let (ax, band) = (self.x0(), band_y(canvas));
        let top = band - NES_RISE * pose.rise;
        let rect = |tex, y, h| Draw::Tex {
            x: ax,
            y,
            w: SLOT_W as f32,
            h,
            tex,
            alpha: 1.0,
        };
        let door = |out: &mut Vec<Draw>| self.nes_door(ax, top, pose.door, out);
        let (centre, w0, h0, foot0) = self.start();
        let upright = (centre, w0, h0, foot0);
        if shut {
            strip(canvas, f.get(ConsoleArt::NesBand), alpha, out);
            self.nes_cart(top, pose, upright, out);
            return;
        }
        out.push(rect(f.get(ConsoleArt::NesBase), top, NES_TALL_H as f32));
        let tray_y = top + NES_TRAY_Y + NES_TRAY_DROP * pose.tray;
        self.nes_tray(ax, tray_y, out);
        let front_cart = pose.slide <= 0.0 && pose.tilt < 1.0;
        if front_cart {
            out.push(rect(f.get(ConsoleArt::NesFrame), top, NES_TALL_H as f32));
            door(out);
            self.nes_cart(top, pose, upright, out);
        } else {
            self.nes_cart(top, pose, upright, out);
            out.push(rect(f.get(ConsoleArt::NesFrame), top, NES_TALL_H as f32));
            door(out);
        }
    }

    fn nes_tray(&self, ax: f32, y: f32, out: &mut Vec<Draw>) {
        let x = ax + NES_TRAY_X;
        out.push(Draw::Rect {
            x,
            y,
            w: NES_TRAY_W,
            h: NES_TRAY_H,
            colour: [0.24, 0.24, 0.27, 1.0],
        });
        out.push(Draw::Rect {
            x,
            y,
            w: NES_TRAY_W,
            h: 2.5,
            colour: [0.52, 0.52, 0.56, 1.0],
        });
        out.push(Draw::Rect {
            x: x + 4.0,
            y: y + NES_TRAY_H - 3.0,
            w: NES_TRAY_W - 8.0,
            h: 3.0,
            colour: [0.11, 0.11, 0.13, 1.0],
        });
    }

    fn nes_door(&self, ax: f32, top: f32, open: f32, out: &mut Vec<Draw>) {
        let hinge = top + NES_DOOR_Y;
        let deg = (open * NES_DOOR_OPEN_DEG).to_radians();
        if open >= 1.0 {
            return;
        }
        let (dw, dh) = (NES_DOOR_W as f32, NES_DOOR_H as f32);
        let x = ax + NES_DOOR_X;
        let h = dh * deg.cos();
        let narrow = dw * 0.07 * deg.sin();
        out.push(Draw::Quad {
            corners: [
                [x, hinge],
                [x + dw, hinge],
                [x + dw - narrow, hinge + h],
                [x + narrow, hinge + h],
            ],
            tex: self.faces.get(ConsoleArt::NesDoor),
            uv: [0.0, 0.0, 1.0, 1.0],
            alpha: 1.0,
        });
    }

    fn nes_cart(
        &self,
        top: f32,
        pose: NesPose,
        upright: ([f32; 2], f32, f32, f32),
        out: &mut Vec<Draw>,
    ) {
        let (centre, w0, h0, foot0) = upright;
        let t = pose.tilt;
        let cx = self.canvas.w / 2.0;
        let sink = NES_TRAY_DROP * pose.tray;
        let shrink = 1.0 - 0.1 * pose.slide;
        let near_y = lerp(foot0, top + NES_TRAY_Y - 8.0 * pose.slide + sink, t);
        let depth = NES_FLAT_DEPTH * (1.0 - 0.25 * pose.slide);
        let far_y = lerp(foot0 - h0, near_y - depth, t);
        let near_w = lerp(w0, NES_FLAT_W * shrink, t);
        let far_w = lerp(w0, NES_FLAT_W * 0.82 * shrink, t);
        let mid = lerp(centre[0], cx, t);
        let shape = match t > 0.0 {
            true => Shape::Strips {
                far: [[mid - far_w / 2.0, far_y], [mid + far_w / 2.0, far_y]],
                near: [[mid - near_w / 2.0, near_y], [mid + near_w / 2.0, near_y]],
                reveal: pose.slide,
                flat: t,
            },
            false => Shape::Flat([centre[0] - w0 / 2.0, foot0 - h0, w0, h0]),
        };
        self.layers(shape, 1.0, out);
        self.alert_on(shape, out);
    }

    fn psx(&self, alpha: f32, out: &mut Vec<Draw>) {
        let canvas = self.canvas;
        let f = self.faces;
        let pose = psx_pose(self.seat, self.eject);
        let settled = self.seat >= 1.0;
        let shut = pose.rise <= 0.0 && pose.lid <= 0.0;
        if settled || shut {
            strip(canvas, f.get(ConsoleArt::PsxBand), alpha, out);
        }
        if settled {
            return;
        }
        let (ax, band) = (self.x0(), band_y(canvas));
        let rise = PSX_RISE * pose.rise;
        if !shut {
            let tall = PSX_TALL_H as f32;
            out.push(Draw::Part {
                x: ax,
                y: band - rise,
                w: SLOT_W as f32,
                h: MOUTH_H + rise,
                tex: f.get(ConsoleArt::PsxBase),
                alpha: 1.0,
                uv: [
                    0.0,
                    (tall - MOUTH_H - rise) / tall,
                    1.0,
                    (MOUTH_H + rise) / tall,
                ],
            });
        }
        let angle = pose.lid * PSX_LID_OPEN_DEG;
        let behind_disc = angle > PSX_VIEW_DEG;
        let hinge = band + PSX_LID_BACK + PSX_RISE - rise;
        if behind_disc && !shut {
            self.psx_lid(ax, hinge, angle, out);
        }
        self.psx_disc(ax, band, pose, out);
        if !behind_disc && !shut {
            self.psx_lid(ax, hinge, angle, out);
        }
    }

    fn psx_lid(&self, ax: f32, back: f32, angle: f32, out: &mut Vec<Draw>) {
        let off = PSX_LID_DEPTH * (PSX_VIEW_DEG - angle).to_radians().sin();
        if off.abs() < 1.0 {
            return;
        }
        let x = ax + PSX_LID_X;
        let (w, free) = (PSX_LID_W as f32, back + off);
        let tex = match angle > PSX_VIEW_DEG {
            true => self.faces.get(ConsoleArt::PsxLidUnder),
            false => self.faces.get(ConsoleArt::PsxLid),
        };
        out.push(Draw::Quad {
            corners: [[x, back], [x + w, back], [x + w, free], [x, free]],
            tex,
            uv: [0.0, 0.0, 1.0, 1.0],
            alpha: 1.0,
        });
    }

    fn psx_disc(&self, ax: f32, band: f32, pose: PsxPose, out: &mut Vec<Draw>) {
        let (centre, w0, _, _) = self.start();
        let disc = DISC_SIZE as f32;
        let hub = [ax + 360.0, band + PSX_HUB_Y + PSX_RISE * (1.0 - pose.rise)];
        let hover = [hub[0], hub[1] - PSX_HOVER];
        let fly = pose.fly;
        let tilt = ease(span(fly, 0.2, 1.0));
        let flown = [
            lerp(centre[0], hover[0], fly),
            lerp(centre[1], hover[1], fly),
        ];
        let size_hover = lerp(w0, disc * PSX_DISC_HOVER, fly);
        let pos = [
            lerp(flown[0], hub[0], pose.lower),
            lerp(flown[1], hub[1], pose.lower) + 3.0 * pose.press,
        ];
        let size =
            lerp(size_hover, disc * PSX_DISC_SEATED, pose.lower) * (1.0 - 0.012 * pose.press);
        let squash = lerp(1.0, 0.5, tilt);
        if fly > 0.5 {
            let k = 1.0 - 0.3 * ease(1.0 - pose.lower);
            let (sw, sh) = (PSX_SHADOW_W as f32 * k, PSX_SHADOW_H as f32 * k);
            out.push(Draw::Tex {
                x: hub[0] - sw / 2.0,
                y: hub[1] + 6.0 - sh / 2.0,
                w: sw,
                h: sh,
                tex: self.faces.get(ConsoleArt::PsxShadow),
                alpha: ease(span(fly, 0.5, 1.0)) * (0.2 + 0.4 * ease(pose.lower)),
            });
        }
        let spin = pose.turns * std::f32::consts::TAU;
        if pose.speed > 0.0 {
            let ghost = disc_corners(pos, size, squash, spin - 0.55 * pose.speed);
            self.layers(Shape::Quad(ghost), 0.22 * pose.speed, out);
        }
        let corners = disc_corners(pos, size, squash, spin);
        self.layers(Shape::Quad(corners), 1.0, out);
        self.alert_on(Shape::Quad(corners), out);
    }
}

fn disc_corners(centre: [f32; 2], size: f32, squash: f32, turn: f32) -> [[f32; 2]; 4] {
    let (sin, cos) = turn.sin_cos();
    let h = size / 2.0;
    [[-h, -h], [h, -h], [h, h], [-h, h]].map(|[x, y]| {
        [
            centre[0] + x * cos - y * sin,
            centre[1] + (x * sin + y * cos) * squash,
        ]
    })
}

fn shape_bounds(shape: Shape) -> [f32; 4] {
    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    let mut grow = |p: [f32; 2]| {
        for i in 0..2 {
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i]);
        }
    };
    match shape {
        Shape::Flat([x, y, w, h]) => {
            grow([x, y]);
            grow([x + w, y + h]);
        }
        Shape::Strips { far, near, .. } => far.into_iter().chain(near).for_each(&mut grow),
        Shape::Quad(c) => c.into_iter().for_each(&mut grow),
    }
    [lo[0], lo[1], hi[0] - lo[0], hi[1] - lo[1]]
}

fn push_shape(shape: Shape, tex: TexId, alpha: f32, out: &mut Vec<Draw>) {
    match shape {
        Shape::Flat([x, y, w, h]) => out.push(Draw::Tex {
            x,
            y,
            w,
            h,
            tex,
            alpha,
        }),
        Shape::Quad(corners) => out.push(Draw::Quad {
            corners,
            tex,
            uv: [0.0, 0.0, 1.0, 1.0],
            alpha,
        }),
        Shape::Strips {
            far,
            near,
            reveal,
            flat,
        } => strips(far, near, [reveal, flat], tex, alpha, out),
    }
}

fn strips(
    far: [[f32; 2]; 2],
    near: [[f32; 2]; 2],
    [reveal, flat]: [f32; 2],
    tex: TexId,
    alpha: f32,
    out: &mut Vec<Draw>,
) {
    let (wf, wn) = (far[1][0] - far[0][0], near[1][0] - near[0][0]);
    let at = |side: usize, v: f32| -> [f32; 2] {
        let (a, b) = (far[side], near[side]);
        let (pf, pn) = ((1.0 - v) / wf, v / wn);
        let k = pn / (pf + pn);
        [lerp(a[0], b[0], k), lerp(a[1], b[1], k)]
    };
    let hidden = 0.92 * reveal - 0.12;
    let overlap = 0.5 / NES_STRIPS as f32;
    for i in 0..NES_STRIPS {
        let (v0, v1) = (
            i as f32 / NES_STRIPS as f32,
            (i + 1) as f32 / NES_STRIPS as f32,
        );
        let mid = (v0 + v1) / 2.0;
        let a = alpha * smooth((mid - hidden) / 0.12);
        if a < 0.01 {
            continue;
        }
        let v1 = (v1 + overlap).min(1.0);
        out.push(Draw::Quad {
            corners: [at(0, v0), at(1, v0), at(1, v1), at(0, v1)],
            tex,
            uv: [0.0, v0, 1.0, v1 - v0],
            alpha: a,
        });
        let shade = flat * NES_FAR_SHADE * (1.0 - mid) * a;
        if shade > 0.004 {
            let (l, r) = (at(0, v0), at(1, v0));
            let (l2, r2) = (at(0, v1), at(1, v1));
            out.push(Draw::Rect {
                x: l[0].max(l2[0]),
                y: l[1],
                w: r[0].min(r2[0]) - l[0].max(l2[0]),
                h: l2[1] - l[1],
                colour: [0.0, 0.0, 0.0, shade],
            });
        }
    }
}
