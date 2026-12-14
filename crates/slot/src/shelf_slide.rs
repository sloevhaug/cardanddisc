use slot_input::Millis;
use slot_ui::{ease, Printed};

pub const SLIDE_MS: Millis = 300;
const MIN_SPAN: f32 = 0.45;
const MAX_LEAD: f32 = 2.0;
const MAX_CARRY: f32 = 3.0;
const MAX_BACK: f32 = 1.0;
const TITLE_OUT_MS: Millis = SLIDE_MS / 2;

pub struct ShelfSlide {
    rows: Vec<usize>,
    from: f32,
    goal: usize,
    t0: Millis,
    dur: Millis,
    carry: Option<f32>,
    title: Printed,
    title_alpha: f32,
    title_t0: Millis,
}

impl ShelfSlide {
    pub fn start(from: usize, to: usize, by: i32, now: Millis, title: (Printed, f32)) -> Self {
        let (rows, start, goal) = match by > 0 {
            true => (vec![from, to], 0.0, 1),
            false => (vec![to, from], 1.0, 0),
        };
        ShelfSlide {
            rows,
            from: start,
            goal,
            t0: now,
            dur: SLIDE_MS,
            carry: None,
            title: title.0,
            title_alpha: title.1,
            title_t0: now,
        }
    }

    pub fn goal_row(&self) -> usize {
        self.rows[self.goal]
    }

    pub fn rows(&self) -> &[usize] {
        &self.rows
    }

    pub fn within(&self, shelves: usize) -> bool {
        self.rows.iter().all(|&r| r < shelves)
    }

    pub fn done(&self, now: Millis) -> bool {
        now >= self.t0 + self.dur
    }

    pub fn cam(&self, now: Millis) -> f32 {
        let u = (now.saturating_sub(self.t0) as f32 / self.dur as f32).clamp(0.0, 1.0);
        let e = match self.carry {
            Some(slope) => slope * (u * (u - 1.0) * (u - 1.0)) + u * u * (3.0 - 2.0 * u),
            None => ease(u),
        };
        self.from + (self.goal as f32 - self.from) * e
    }

    pub fn visible(&self, now: Millis) -> impl Iterator<Item = (usize, f32)> + '_ {
        let cam = self.cam(now);
        self.rows
            .iter()
            .enumerate()
            .map(move |(k, &row)| (row, k as f32 - cam))
            .filter(|(_, off)| off.abs() < 1.0)
    }

    pub fn arrival(&self, now: Millis) -> f32 {
        (1.0 - (self.goal as f32 - self.cam(now)).abs()).clamp(0.0, 1.0)
    }

    pub fn other_row(&self, now: Millis) -> usize {
        let lo = self.cam(now).floor() as usize;
        let hi = (lo + 1).min(self.rows.len() - 1);
        self.rows[if self.goal == hi { lo } else { hi }]
    }

    pub fn title(&self, now: Millis) -> (Printed, f32) {
        let gone = now.saturating_sub(self.title_t0) as f32 / TITLE_OUT_MS as f32;
        (self.title, self.title_alpha * (1.0 - gone.clamp(0.0, 1.0)))
    }

    pub fn retarget(&mut self, to: usize, by: i32, now: Millis, title: (Printed, f32)) {
        let mut cam = self.cam(now);
        let speed = self.cam(now + 1) - cam;
        if by > 0 {
            self.goal += 1;
            if self.goal == self.rows.len() {
                self.rows.push(to);
            } else {
                self.rows[self.goal] = to;
            }
        } else if self.goal == 0 {
            self.rows.insert(0, to);
            cam += 1.0;
        } else {
            self.goal -= 1;
            self.rows[self.goal] = to;
        }
        let lead = self.goal as f32 - cam;
        self.from = self.goal as f32 - lead.clamp(-MAX_LEAD, MAX_LEAD);
        let cam = self.from;
        self.t0 = now;
        self.dur =
            (SLIDE_MS as f32 * (self.goal as f32 - cam).abs().clamp(MIN_SPAN, 1.0)) as Millis;
        let span = self.goal as f32 - cam;
        let slope = speed * self.dur as f32 / span;
        self.carry = Some(slope.clamp(-MAX_BACK, MAX_CARRY));
        if title.1 > self.title(now).1 {
            self.title = title.0;
            self.title_alpha = title.1;
            self.title_t0 = now;
        }
    }
}
