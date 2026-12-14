/// A placed bitmap of a rendered console, in the 720x480 frame the renders were made in.
/// `at` is the row of the packed bitmap where this frame starts.
#[derive(Copy, Clone, Debug)]
pub struct Sprite {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub at: f32,
}

/// The 3x4 projection matrix of the camera a console was rendered with. Points are in
/// millimetres in the model's own space: X right, Y away from the player, Z up, the front
/// face of the console at Y = 0.
#[derive(Copy, Clone, Debug)]
pub struct Camera(pub [[f32; 4]; 3]);

pub type Point3 = [f32; 3];

impl Camera {
    pub fn project(&self, p: Point3) -> [f32; 2] {
        let row = |r: &[f32; 4]| r[0] * p[0] + r[1] * p[1] + r[2] * p[2] + r[3];
        let w = row(&self.0[2]);
        [row(&self.0[0]) / w, row(&self.0[1]) / w]
    }

    /// The four corners (top-left, top-right, bottom-right, bottom-left) of the rectangle
    /// spanned from `origin` by `u` (to the right edge) and `v` (to the bottom edge).
    pub fn rect(&self, origin: Point3, u: Point3, v: Point3) -> [[f32; 2]; 4] {
        let at = |s: f32, t: f32| {
            self.project([
                origin[0] + u[0] * s + v[0] * t,
                origin[1] + u[1] * s + v[1] * t,
                origin[2] + u[2] * s + v[2] * t,
            ])
        };
        [at(0.0, 0.0), at(1.0, 0.0), at(1.0, 1.0), at(0.0, 1.0)]
    }

    /// `strips` horizontal slices of the same rectangle between `t0` and `t1` down its
    /// height, each with its own corners and the matching part of `uv`, so that a bitmap
    /// stays in perspective although a quad is only ever drawn with affine interpolation.
    pub fn slices(
        &self,
        origin: Point3,
        u: Point3,
        v: Point3,
        [t0, t1]: [f32; 2],
        strips: usize,
    ) -> Vec<([[f32; 2]; 4], [f32; 4])> {
        let at = |s: f32, t: f32| {
            self.project([
                origin[0] + u[0] * s + v[0] * t,
                origin[1] + u[1] * s + v[1] * t,
                origin[2] + u[2] * s + v[2] * t,
            ])
        };
        (0..strips)
            .map(|i| {
                let a = t0 + (t1 - t0) * i as f32 / strips as f32;
                let b = t0 + (t1 - t0) * (i + 1) as f32 / strips as f32;
                (
                    [at(0.0, a), at(1.0, a), at(1.0, b), at(0.0, b)],
                    [0.0, a, 1.0, b - a],
                )
            })
            .collect()
    }
}
