use slot_store::Platform;
use slot_ui::{
    NES_CLICK_AT, NES_EJECT_CLICK_AT, NES_EJECT_SLIDE_AT, NES_SLIDE_AT, PSX_EJECT_LIFT_AT,
    PSX_EJECT_SPIN_AT, PSX_EJECT_THUNK_AT, PSX_SNAP_AT, PSX_SPIN_AT, PSX_THUNK_AT, SNES_THUD_AT,
};

use crate::app::{EJECT_S, INSERT_S, SEATED_AT};
use crate::audio::Sfx;

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct SeatCue {
    pub sfx: Sfx,
    pub at: f32,
}

/// How long a cart takes to go in and come out, and which sounds land when. `at` is the moment
/// the sound's loudest point is heard, in seconds into the motion.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct SeatSpec {
    pub seated_at: f32,
    pub insert_s: f32,
    pub eject_s: f32,
    pub insert: &'static [SeatCue],
    pub eject: &'static [SeatCue],
}

const fn cue(sfx: Sfx, at: f32) -> SeatCue {
    SeatCue { sfx, at }
}

const SNES_SEATED_AT: f32 = 0.55;
const SNES_EJECT_S: f32 = 0.50;
const NES_SEATED_AT: f32 = 0.95;
const NES_EJECT_S: f32 = 0.85;
const PSX_SEATED_AT: f32 = 1.35;
const PSX_EJECT_S: f32 = 1.10;
const HOLD_S: f32 = INSERT_S - SEATED_AT;

pub const HANDHELD: SeatSpec = SeatSpec {
    seated_at: SEATED_AT,
    insert_s: INSERT_S,
    eject_s: EJECT_S,
    insert: &[cue(Sfx::Insert, SEATED_AT)],
    eject: &[cue(Sfx::Eject, Sfx::Eject.lead())],
};

pub const SNES: SeatSpec = SeatSpec {
    seated_at: SNES_SEATED_AT,
    insert_s: SNES_SEATED_AT + HOLD_S,
    eject_s: SNES_EJECT_S,
    insert: &[cue(Sfx::SnesInsert, SNES_THUD_AT * SNES_SEATED_AT)],
    eject: &[cue(Sfx::SnesEject, Sfx::SnesEject.lead())],
};

pub const NES: SeatSpec = SeatSpec {
    seated_at: NES_SEATED_AT,
    insert_s: NES_SEATED_AT + HOLD_S,
    eject_s: NES_EJECT_S,
    insert: &[
        cue(Sfx::NesSlide, NES_SLIDE_AT * NES_SEATED_AT),
        cue(Sfx::NesClick, NES_CLICK_AT * NES_SEATED_AT),
    ],
    eject: &[
        cue(Sfx::NesPop, NES_EJECT_CLICK_AT * NES_EJECT_S),
        cue(Sfx::NesSlide, NES_EJECT_SLIDE_AT * NES_EJECT_S),
    ],
};

pub const PSX: SeatSpec = SeatSpec {
    seated_at: PSX_SEATED_AT,
    insert_s: PSX_SEATED_AT + HOLD_S,
    eject_s: PSX_EJECT_S,
    insert: &[
        cue(Sfx::PsxSnap, PSX_SNAP_AT * PSX_SEATED_AT),
        cue(Sfx::PsxSpin, PSX_SPIN_AT * PSX_SEATED_AT),
        cue(Sfx::PsxThunk, PSX_THUNK_AT * PSX_SEATED_AT),
    ],
    eject: &[
        cue(Sfx::PsxSpinDown, PSX_EJECT_SPIN_AT * PSX_EJECT_S),
        cue(Sfx::PsxSnap, PSX_EJECT_LIFT_AT * PSX_EJECT_S),
        cue(Sfx::PsxThunk, PSX_EJECT_THUNK_AT * PSX_EJECT_S),
    ],
};

pub fn spec(platform: Platform) -> &'static SeatSpec {
    match platform {
        Platform::Gba | Platform::Gbav | Platform::Gb | Platform::Gbc => &HANDHELD,
        #[cfg(feature = "nds")]
        Platform::Nds => &HANDHELD,
        Platform::Snes => &SNES,
        Platform::Nes => &NES,
        Platform::Psx => &PSX,
    }
}

/// The sound whose loudest point lands inside this step of the motion, if any. `rate` is how
/// much faster than real time the motion is running.
pub fn cue_between(cues: &[SeatCue], was: f32, now: f32, rate: f32) -> Option<Sfx> {
    cues.iter()
        .filter(|c| {
            let at = c.at - c.sfx.lead() * rate;
            was < at && now >= at
        })
        .map(|c| c.sfx)
        .next_back()
}
