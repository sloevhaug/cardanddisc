use slot_gfx::{Canvas, Draw, TexId};
use slot_store::{Cart, Platform};

use crate::bitmaps::{ConsoleArt, SLOT_W};
use crate::cart::{cart_box, label_colour, label_text};
use crate::cart_art::{self, psx as case};
use crate::console_art::{nes, psx, snes};
use crate::console_cam::{Point3, Sprite};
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
            Console::Snes => Some((self.get(ConsoleArt::SnesBand), self.get(ConsoleArt::Clear))),
            Console::Nes => Some((self.get(ConsoleArt::NesBand), self.get(ConsoleArt::Clear))),
            Console::Psx => Some((self.get(ConsoleArt::PsxBand), self.get(ConsoleArt::Clear))),
        }
    }

    pub fn plugged(&self, console: Console) -> Option<TexId> {
        match console {
            Console::Handheld => None,
            Console::Snes => Some(self.get(ConsoleArt::SnesBand)),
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
        (Console::Handheld, _) => seat,
        (Console::Snes | Console::Nes | Console::Psx, false) => ease(span(seat, 0.0, 0.3)),
        (Console::Snes | Console::Nes | Console::Psx, true) => {
            1.0 - ease(span(1.0 - seat, 0.45, 0.85))
        }
    }
}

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

pub const PSX_SNAP_AT: f32 = 0.65;
pub const PSX_SPIN_AT: f32 = 0.69;
pub const PSX_THUNK_AT: f32 = 0.92;
pub const PSX_EJECT_LIFT_AT: f32 = 0.36;
pub const PSX_EJECT_SPIN_AT: f32 = 0.10;
pub const PSX_EJECT_THUNK_AT: f32 = 0.80;

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct PsxPose {
    pub rise: f32,
    pub lid: f32,
    /// The case: how far it has moved from the shelf to the hero spot, how far its cover is open, how
    /// far the disc has come up out of the tray, and how far the case has slipped away.
    pub hero: f32,
    pub open: f32,
    pub lift: f32,
    pub away: f32,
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
        let squared = (rest.ceil() - rest) * ease(span(e, to, 0.60));
        return PsxPose {
            rise: ease_out(span(e, 0.0, 0.16)) * (1.0 - ease(span(e, PSX_EJECT_THUNK_AT, 1.0))),
            lid: ease(span(e, 0.02, 0.16)) * (1.0 - ease_in(span(e, 0.64, PSX_EJECT_THUNK_AT))),
            hero: 1.0 - ease(span(e, 0.88, 1.0)),
            open: 1.0 - ease(span(e, 0.74, 0.88)),
            lift: 1.0 - ease_in(span(e, 0.64, 0.72)),
            away: 1.0 - ease(span(e, 0.28, 0.50)),
            fly: ease(1.0 - span(e, 0.44, 0.64)),
            lower: 1.0 - ease_out(span(e, PSX_EJECT_LIFT_AT, 0.44)),
            press: 0.0,
            turns: PSX_EJECT_TURNS * travelled + squared,
            speed: slow,
        };
    }
    let (turns, u) = spun_up(s);
    let landed = span(s, PSX_SNAP_AT, PSX_SNAP_AT + 0.08);
    PsxPose {
        rise: ease_out(span(s, 0.0, 0.16)) * (1.0 - ease(span(s, PSX_THUNK_AT, 1.0))),
        lid: ease(span(s, 0.04, 0.18)) * (1.0 - ease_in(span(s, 0.76, PSX_THUNK_AT))),
        hero: ease(span(s, 0.0, 0.14)),
        open: ease(span(s, 0.10, 0.30)),
        lift: ease(span(s, 0.32, 0.40)),
        away: ease(span(s, 0.36, 0.58)),
        fly: ease(span(s, 0.38, 0.56)),
        lower: ease_in(span(s, 0.56, PSX_SNAP_AT)),
        press: (std::f32::consts::PI * landed).sin() * (1.0 - landed),
        turns,
        speed: ease(u),
    }
}

const CART_W_PX: f32 = cart_art::snes::CART_SIZE.0 as f32;
const CART_H_PX: f32 = cart_art::snes::CART_SIZE.1 as f32;
const SNES_CATCH: f32 = 0.6;
const SNES_SEAT_DEPTH: f32 = 50.0;
const SNES_ZOOM_BEGIN: f32 = 0.3;

fn snes_rise(seat: f32, eject: bool) -> f32 {
    if eject {
        let e = 1.0 - seat;
        return ease_out(span(e, 0.0, 0.2)) * (1.0 - ease(span(e, 0.8, 1.0)));
    }
    ease_out(span(seat, 0.0, SNES_ZOOM_BEGIN)) * (1.0 - ease(span(seat, 0.88, 1.0)))
}

const NES_CART_DEPTH: f32 = cart_art::nes::CART_MM[2];
const NES_CART_WIDTH: f32 = cart_art::nes::CART_MM[0];
const NES_CART_FAR: f32 = -126.0;
const NES_CART_IN: f32 = -10.0;
const NES_DOOR_BEHIND_DEG: f32 = 50.0;
const NES_STRIPS: usize = 10;

const PSX_DISC_R: f32 = 60.0;
const PSX_HERO_SCALE: f32 = 0.68;
const PSX_HERO_AT: [f32; 2] = [205.0, 14.0];
const PSX_AWAY: [f32; 2] = [-130.0, -40.0];
const PSX_LIFT_MM: f32 = 26.0;
const PSX_COVER_DEG: f32 = 118.0;
const PSX_HOVER: Point3 = [-34.0, 26.0, 64.0];
const PSX_LID_BEHIND: f32 = 78.0;
const PSX_SPIN_TURNS: f32 = 13.0;
const PSX_SPIN_RAMP: f32 = 0.2;
const PSX_EJECT_TURNS: f32 = 6.0;
const PSX_STRIPS: usize = 10;

fn to_rise(top: f32, rise: f32) -> f32 {
    (OUT_H_F - MOUTH_H - top) * (1.0 - rise.clamp(0.0, 1.0))
}

const OUT_H_F: f32 = slot_gfx::OUT_H as f32;

#[derive(Copy, Clone, Debug)]
struct Stage {
    x: f32,
    y: f32,
}

impl Stage {
    fn at(&self, p: [f32; 2]) -> [f32; 2] {
        [p[0] + self.x, p[1] + self.y]
    }

    fn corners(&self, c: [[f32; 2]; 4]) -> [[f32; 2]; 4] {
        c.map(|p| self.at(p))
    }
}

#[derive(Copy, Clone)]
struct PsxPlace {
    tl: [f32; 2],
    k: f32,
    alpha: f32,
}

impl PsxPlace {
    fn at(&self, p: [f32; 2]) -> [f32; 2] {
        [
            self.tl[0] + self.k * (p[0] - case::ORIGIN[0]),
            self.tl[1] + self.k * (p[1] - case::ORIGIN[1]),
        ]
    }
}

#[derive(Clone)]
enum Shape {
    Quad([[f32; 2]; 4], [f32; 4]),
}

fn mix2(a: [f32; 2], b: [f32; 2], k: f32) -> [f32; 2] {
    [lerp(a[0], b[0], k), lerp(a[1], b[1], k)]
}

fn mix_quad(a: [[f32; 2]; 4], b: [[f32; 2]; 4], k: f32) -> [[f32; 2]; 4] {
    [0, 1, 2, 3].map(|i| mix2(a[i], b[i], k))
}

fn slices_of(c: [[f32; 2]; 4], strips: usize) -> Vec<([[f32; 2]; 4], [f32; 4])> {
    let at = |s: f32, t: f32| {
        let l = mix2(c[0], c[3], t);
        let r = mix2(c[1], c[2], t);
        mix2(l, r, s)
    };
    (0..strips)
        .map(|i| {
            let a = i as f32 / strips as f32;
            let b = (i + 1) as f32 / strips as f32;
            (
                [at(0.0, a), at(1.0, a), at(1.0, b), at(0.0, b)],
                [0.0, a, 1.0, b - a],
            )
        })
        .collect()
}

pub struct ConsoleChrome<'a> {
    pub cart: &'a Cart,
    pub face: Option<TexId>,
    pub disc: Option<TexId>,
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

    fn stage(&self, top: f32, rise: f32) -> Stage {
        Stage {
            x: self.x0(),
            y: band_y(self.canvas) - (OUT_H_F - MOUTH_H) + to_rise(top, rise),
        }
    }

    fn start(&self) -> ([f32; 2], f32, f32, f32) {
        let (cw, ch) = cart_box(self.cart.platform);
        let (cw, ch) = (cw as f32, ch as f32);
        let scale = self.scale.clamp(0.0, 1.0);
        let (w, h) = (cw * scale, ch * scale);
        let foot = foot_y(self.canvas, ch);
        ([self.rest + w / 2.0, foot - h / 2.0], w, h, foot)
    }

    fn shelf_corners(&self) -> [[f32; 2]; 4] {
        let (centre, w, h, _) = self.start();
        let (l, r, t, b) = (
            centre[0] - w / 2.0,
            centre[0] + w / 2.0,
            centre[1] - h / 2.0,
            centre[1] + h / 2.0,
        );
        [[l, t], [r, t], [r, b], [l, b]]
    }

    fn sprite(
        &self,
        st: Stage,
        s: &Sprite,
        art: (ConsoleArt, (u32, u32)),
        alpha: f32,
        out: &mut Vec<Draw>,
    ) {
        let (tex, (aw, ah)) = (self.faces.get(art.0), art.1);
        let (x, y) = (st.x + s.x, st.y + s.y);
        let bottom = band_y(self.canvas) + MOUTH_H;
        let h = s.h.min(bottom - y);
        if h <= 0.0 || alpha <= 0.0 {
            return;
        }
        out.push(Draw::Part {
            x,
            y,
            w: s.w,
            h,
            tex,
            alpha,
            uv: [0.0, s.at / ah as f32, s.w / aw as f32, h / ah as f32],
        });
    }

    fn layers(&self, shape: Shape, alpha: f32, out: &mut Vec<Draw>) {
        let faces = self.behind.into_iter().flatten().chain(self.face);
        let mut any = false;
        for tex in faces {
            any = true;
            push_shape(&shape, tex, alpha, out);
        }
        if !any {
            let c = label_colour(&label_text(self.cart));
            let bounds = shape_bounds(&shape);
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
        let [x, y, w, h] = shape_bounds(&shape);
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

    fn disc_strips(&self, parts: Vec<([[f32; 2]; 4], [f32; 4])>, alpha: f32, out: &mut Vec<Draw>) {
        for (corners, uv) in parts {
            match self.disc {
                Some(tex) => push_shape(&Shape::Quad(corners, uv), tex, alpha, out),
                None => self.layers(Shape::Quad(corners, uv), alpha, out),
            }
        }
    }

    fn strips(&self, parts: Vec<([[f32; 2]; 4], [f32; 4])>, alpha: f32, out: &mut Vec<Draw>) {
        for (corners, uv) in parts {
            self.layers(Shape::Quad(corners, uv), alpha, out);
        }
    }

    fn snes(&self, slot_alpha: f32, chrome: f32, held: bool, out: &mut Vec<Draw>) {
        let seat = self.seat.clamp(0.0, 1.0);
        let f = self.faces;
        strip(self.canvas, f.get(ConsoleArt::SnesBand), slot_alpha, out);

        let rise = snes_rise(seat, self.eject);
        let st = self.stage(snes::TOP, rise);
        let body = (ConsoleArt::SnesBody, snes::BODY_SIZE);
        if rise > 0.0 {
            self.sprite(st, &snes::BODY, body, slot_alpha, out);
        }
        let seat_z = snes::DECK_Z - SNES_SEAT_DEPTH;
        let hi_z = seat_z + SNES_SEAT_DEPTH / (1.0 - SNES_CATCH);
        let travel = match self.eject {
            true => snes_eject_travel(seat, SNES_CATCH),
            false => snes_insert_travel(seat, SNES_CATCH),
        };
        let open = smooth(span(travel, SNES_CATCH - 0.03, SNES_CATCH + 0.12));
        let frame = (open * (snes::FLAP_FRAMES - 1) as f32).round() as usize;
        let flaps = (ConsoleArt::SnesFlaps, snes::FLAPS_SIZE);
        self.sprite(st, &snes::FLAPS[frame], flaps, slot_alpha, out);

        let (w, h) = (snes::CART_W, snes::CART_W * CART_H_PX / CART_W_PX);
        let z = lerp(hi_z, seat_z, travel);
        let y = snes::SLOT_Y - snes::CART_T / 2.0;
        let k = smooth(travel / SNES_CATCH);
        let cam = &snes::CAMERA;
        let hold = [-w / 2.0, y, z + h];
        let corners = match k >= 1.0 {
            true => st.corners(cam.rect(hold, [w, 0.0, 0.0], [0.0, 0.0, -h])),
            false => mix_quad(
                self.shelf_corners(),
                st.corners(cam.rect(hold, [w, 0.0, 0.0], [0.0, 0.0, -h])),
                k,
            ),
        };
        let cart_alpha = if seat >= 1.0 && !held { chrome } else { 1.0 };
        let shape = Shape::Quad(corners, [0.0, 0.0, 1.0, 1.0]);
        self.layers(shape.clone(), cart_alpha, out);
        let back = cam.project([hold[0], hold[1] + snes::CART_T, hold[2]]);
        let near = cam.project(hold);
        let lift = [(back[0] - near[0]) * k, (back[1] - near[1]) * k];
        let [tl, tr, ..] = corners;
        out.push(Draw::Quad {
            corners: [
                [tl[0] + lift[0], tl[1] + lift[1]],
                [tr[0] + lift[0], tr[1] + lift[1]],
                tr,
                tl,
            ],
            tex: self.faces.get(ConsoleArt::SnesCartTop),
            uv: [0.0, 0.0, 1.0, 1.0],
            alpha: cart_alpha,
        });
        self.alert_on(shape, out);
        let front = if self.over { chrome } else { slot_alpha };
        let overlay = (ConsoleArt::SnesFront, snes::FRONT_SIZE);
        self.sprite(st, &snes::FRONT, overlay, front, out);
    }

    fn nes(&self, alpha: f32, out: &mut Vec<Draw>) {
        let f = self.faces;
        let pose = nes_pose(self.seat, self.eject);
        strip(self.canvas, f.get(ConsoleArt::NesBand), alpha, out);
        if self.seat >= 1.0 {
            return;
        }
        let st = self.stage(nes::TOP, pose.rise);
        let hero = pose.rise > 0.0 || pose.door > 0.0;
        let cam = &nes::CAMERA;
        let tray_drop = nes::TRAY_DROP * pose.tray;
        let top_z = nes::TRAY_Z + 17.0 - tray_drop;
        let y_far = lerp(NES_CART_FAR, NES_CART_IN, pose.slide) + NES_CART_DEPTH;
        let width = NES_CART_WIDTH;
        let origin = [-width / 2.0, y_far, top_z];
        let (across, down) = ([width, 0.0, 0.0], [0.0, -NES_CART_DEPTH, 0.0]);
        let flat = |t0: f32, t1: f32| cam.slices(origin, across, down, [t0, t1], NES_STRIPS);
        let door_angle = pose.door * nes::DOOR_DEG;
        let door_idx = (pose.door * (nes::DOOR_FRAMES - 1) as f32).round() as usize;
        let door = |out: &mut Vec<Draw>| {
            let art = (ConsoleArt::NesDoor, nes::DOOR_SIZE);
            self.sprite(st, &nes::DOOR[door_idx], art, 1.0, out);
        };
        if hero {
            self.sprite(
                st,
                &nes::BODY,
                (ConsoleArt::NesBody, nes::BODY_SIZE),
                1.0,
                out,
            );
            let at = (pose.tray.clamp(0.0, 1.0) * nes::TRAY.len() as f32).round() as usize;
            if at > 0 {
                let art = (ConsoleArt::NesTray, nes::TRAY_SIZE);
                self.sprite(st, &nes::TRAY[at - 1], art, 1.0, out);
            }
        }
        let flat_pose = pose.tilt >= 1.0;
        let inside = (y_far / NES_CART_DEPTH).clamp(0.0, 1.0);
        if hero && flat_pose && inside > 0.0 {
            let parts = flat(0.0, inside);
            self.strips(
                parts
                    .into_iter()
                    .map(|(c, uv)| (st.corners(c), uv))
                    .collect(),
                1.0,
                out,
            );
        }
        if hero {
            self.sprite(
                st,
                &nes::SHELL,
                (ConsoleArt::NesShell, nes::SHELL_SIZE),
                1.0,
                out,
            );
        }
        let open_door = door_angle > NES_DOOR_BEHIND_DEG;
        if hero && open_door {
            door(out);
        }
        if !flat_pose || !hero {
            let shelf = self.shelf_corners();
            let target = st.corners(cam.rect(origin, across, down));
            let corners = mix_quad(shelf, target, pose.tilt);
            let shape = Shape::Quad(corners, [0.0, 0.0, 1.0, 1.0]);
            self.strips(slices_of(corners, NES_STRIPS), 1.0, out);
            self.alert_on(shape, out);
        } else if inside < 1.0 {
            let parts = flat(inside, 1.0);
            self.strips(
                parts
                    .into_iter()
                    .map(|(c, uv)| (st.corners(c), uv))
                    .collect(),
                1.0,
                out,
            );
        }
        if hero && !open_door {
            door(out);
        }
    }

    fn psx(&self, alpha: f32, out: &mut Vec<Draw>) {
        let f = self.faces;
        let pose = psx_pose(self.seat, self.eject);
        strip(self.canvas, f.get(ConsoleArt::PsxBand), alpha, out);
        if self.seat >= 1.0 {
            return;
        }
        let st = self.stage(psx::TOP, pose.rise);
        let hero = pose.rise > 0.0 || pose.lid > 0.0;
        let angle = pose.lid * psx::OPEN_DEG;
        let behind_disc = angle > PSX_LID_BEHIND;
        let lid = |out: &mut Vec<Draw>| {
            let at = (pose.lid * (psx::FRAMES - 1) as f32).round() as usize;
            let art = (ConsoleArt::PsxLid, psx::LID_SIZE);
            self.sprite(st, &psx::LID[at], art, 1.0, out);
        };
        if hero {
            self.sprite(
                st,
                &psx::BODY,
                (ConsoleArt::PsxBody, psx::BODY_SIZE),
                1.0,
                out,
            );
        }
        if hero && behind_disc {
            lid(out);
        }
        let place = self.psx_place(&pose);
        self.psx_tray(&place, &pose, out);
        if pose.open * PSX_COVER_DEG < 90.0 {
            self.psx_disc(st, &place, pose, out);
            self.psx_cover(&place, &pose, out);
        } else {
            self.psx_cover(&place, &pose, out);
            self.psx_disc(st, &place, pose, out);
        }
        if hero && !behind_disc {
            lid(out);
        }
    }

    fn psx_place(&self, pose: &PsxPose) -> PsxPlace {
        let [l, t] = self.shelf_corners()[0];
        let (w, _) = cart_box(self.cart.platform);
        let s0 = self.shelf_corners()[1][0] - l;
        let k = lerp(s0 / w as f32, PSX_HERO_SCALE, pose.hero);
        let tl = mix2([l, t], PSX_HERO_AT, pose.hero);
        PsxPlace {
            tl: [
                tl[0] + PSX_AWAY[0] * pose.away,
                tl[1] + PSX_AWAY[1] * pose.away,
            ],
            k,
            alpha: 1.0 - pose.away,
        }
    }

    fn psx_tray(&self, place: &PsxPlace, pose: &PsxPose, out: &mut Vec<Draw>) {
        if pose.open <= 0.0 || place.alpha <= 0.0 {
            return;
        }
        let t = &case::TRAY;
        let c = [
            [t.x, t.y],
            [t.x + t.w, t.y],
            [t.x + t.w, t.y + t.h],
            [t.x, t.y + t.h],
        ];
        out.push(Draw::Quad {
            corners: c.map(|p| place.at(p)),
            tex: self.faces.get(ConsoleArt::PsxTray),
            uv: [0.0, 0.0, 1.0, 1.0],
            alpha: place.alpha,
        });
    }

    fn psx_cover(&self, place: &PsxPlace, pose: &PsxPose, out: &mut Vec<Draw>) {
        if place.alpha <= 0.0 {
            return;
        }
        let theta = (pose.open * PSX_COVER_DEG).to_radians();
        let (sin, cos) = theta.sin_cos();
        let [w, h] = case::CASE_MM;
        let ry = -case::HINGE_Y;
        let at = |x: f32, z: f32| {
            let wx = x * cos + ry * sin;
            let wy = case::HINGE_Y + (-x * sin + ry * cos);
            place.at(case::CAMERA.project([wx, wy, z]))
        };
        let inside = theta.cos() < 0.0;
        let strips = (0..PSX_STRIPS).map(|i| {
            let a = i as f32 / PSX_STRIPS as f32;
            let b = (i + 1) as f32 / PSX_STRIPS as f32;
            let (xa, xb) = (a * w, b * w);
            if inside {
                (
                    [at(xb, h), at(xa, h), at(xa, 0.0), at(xb, 0.0)],
                    [1.0 - b, 0.0, b - a, 1.0],
                )
            } else {
                (
                    [at(xa, h), at(xb, h), at(xb, 0.0), at(xa, 0.0)],
                    [a, 0.0, b - a, 1.0],
                )
            }
        });
        let mut corners = None;
        for (c, uv) in strips {
            corners = Some(corners.map_or(c, |k: [[f32; 2]; 4]| [k[0], c[1], c[2], k[3]]));
            match inside {
                true => out.push(Draw::Quad {
                    corners: c,
                    tex: self.faces.get(ConsoleArt::PsxCaseBack),
                    uv,
                    alpha: place.alpha,
                }),
                false => self.layers(Shape::Quad(c, uv), place.alpha, out),
            }
        }
        if let Some(c) = corners.filter(|_| !inside) {
            self.alert_on(Shape::Quad(c, [0.0, 0.0, 1.0, 1.0]), out);
        }
    }

    fn psx_disc(&self, st: Stage, place: &PsxPlace, pose: PsxPose, out: &mut Vec<Draw>) {
        if pose.open <= 0.0 && pose.fly <= 0.0 {
            return;
        }
        let cam = &psx::CAMERA;
        let hub = [psx::SPINDLE[0], psx::SPINDLE[1], psx::SEAT_Z];
        let hover = [
            hub[0] + PSX_HOVER[0],
            hub[1] + PSX_HOVER[1],
            hub[2] + PSX_HOVER[2],
        ];
        let spin = pose.turns * std::f32::consts::TAU;
        let disc = |c: Point3, turn: f32| -> [[f32; 2]; 4] {
            let (sin, cos) = turn.sin_cos();
            let at = |x: f32, y: f32| {
                let (x, y) = (x * cos - y * sin, x * sin + y * cos);
                st.at(cam.project([c[0] + x, c[1] + y, c[2]]))
            };
            let r = PSX_DISC_R;
            [at(-r, r), at(r, r), at(r, -r), at(-r, -r)]
        };
        let pos = [
            lerp(hover[0], hub[0], pose.lower),
            lerp(hover[1], hub[1], pose.lower),
            lerp(hover[2], hub[2], pose.lower) - 1.2 * pose.press,
        ];
        let [dx, dy, dz] = case::DISC_AT;
        let r = case::DISC_R;
        let dy = dy - PSX_LIFT_MM * pose.lift;
        let in_case = [(-r, r), (r, r), (r, -r), (-r, -r)]
            .map(|(x, z)| place.at(case::CAMERA.project([dx + x, dy, dz + z])));
        let quad = |turn: f32| match pose.fly >= 1.0 {
            true => disc(pos, turn),
            false => mix_quad(in_case, disc(pos, turn), pose.fly),
        };
        if pose.fly > 0.5 {
            let k = 1.0 - 0.25 * ease(1.0 - pose.lower);
            let c = disc(
                [pos[0], pos[1], hub[2] - 5.0 - 40.0 * (1.0 - pose.lower)],
                0.0,
            );
            let mid = [(c[0][0] + c[2][0]) / 2.0, (c[0][1] + c[2][1]) / 2.0];
            let shrink = |p: [f32; 2]| [mid[0] + (p[0] - mid[0]) * k, mid[1] + (p[1] - mid[1]) * k];
            out.push(Draw::Quad {
                corners: c.map(shrink),
                tex: self.faces.get(ConsoleArt::PsxShadow),
                uv: [0.0, 0.0, 1.0, 1.0],
                alpha: ease(span(pose.fly, 0.5, 1.0)) * (0.25 + 0.45 * ease(pose.lower)),
            });
        }
        if pose.speed > 0.0 {
            let ghost = quad(spin - 0.55 * pose.speed);
            self.disc_strips(
                slices_of(ghost, PSX_STRIPS),
                0.22 * pose.speed * place.alpha,
                out,
            );
        }
        let corners = quad(spin);
        self.disc_strips(slices_of(corners, PSX_STRIPS), 1.0, out);
    }
}

fn shape_bounds(shape: &Shape) -> [f32; 4] {
    match shape {
        Shape::Quad(c, _) => {
            let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
            for p in c {
                for i in 0..2 {
                    lo[i] = lo[i].min(p[i]);
                    hi[i] = hi[i].max(p[i]);
                }
            }
            [lo[0], lo[1], hi[0] - lo[0], hi[1] - lo[1]]
        }
    }
}

fn push_shape(shape: &Shape, tex: TexId, alpha: f32, out: &mut Vec<Draw>) {
    match shape {
        Shape::Quad(corners, uv) => out.push(Draw::Quad {
            corners: *corners,
            tex,
            uv: *uv,
            alpha,
        }),
    }
}
