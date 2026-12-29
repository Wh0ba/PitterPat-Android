use super::*;
use glam::{Vec2, vec2};

pub struct Hull {
    pub head: [Vec3; 2],
    pub thorax: [Vec3; 2],
    pub belly: [Vec3; 2],
    pub rump: [Vec3; 2],
    pub throat: f32,
    pub tail: [Vec3; 2],
    pub curl: Vec2,
    pub wing: Option<Wing>,
}

const NO_FLESH: Flesh = Flesh { girth: [0.01; 4], paw: Vec3::splat(0.01), toes: 0.0, paint: Paint::Fur };

pub const DRIFTER: GaitStyle = GaitStyle::PLAIN;

impl Hull {
    pub fn frame(self) -> Frame {
        let (chest, skull) = (self.thorax[0], self.head[0]);
        let stub = Limb::none(self.belly[0]);
        Frame {
            spine: Spine {
                sacrum: self.rump[0].lerp(self.belly[0], 0.5),
                waist: self.belly[0].lerp(chest, 0.5),
                neck: chest.lerp(skull, 0.35),
                atlas: chest.lerp(skull, 0.65),
                jaw: skull + vec3(self.head[1].x * 0.4, 0.0, -self.head[1].z * 0.4),
                vertebrae: [7, 13, 6, 0, 20],
            },
            thorax: self.thorax,
            belly: self.belly,
            rump: self.rump,
            throat: [self.throat; 2],
            head: self.head,
            ear: skull,
            tail_from: self.tail[0],
            tail_to: self.tail[1],
            tail_rest: self.curl,
            fore: stub,
            hind: stub,
            fore_flesh: NO_FLESH,
            hind_flesh: NO_FLESH,
            wing: self.wing,
        }
    }
}

pub fn sleek(f: &Frame) -> Vec<Part> {
    let mut p = f.trunk();
    p[4].k = 0.14;
    p
}

pub fn fish_face(eye_az: f32, eye_el: f32, mouth_el: f32) -> Face {
    Face {
        eye_az,
        eye_el,
        eye_size: vec2(0.029, 0.036),
        nose_el: 0.0,
        nose_size: Vec3::ZERO,
        mouth: Mouth::Smile,
        mouth_el,
        cheek: vec2(eye_az * 0.86, eye_el - 20.0),
    }
}

pub fn flat_fins(p: &mut Vec<Part>, bone: usize, [root, tip]: [Vec3; 2], r: [f32; 2], paint: Paint) {
    for s in [1.0, -1.0] {
        p.push(fin(bone, [mirror(root, s), mirror(tip, s)], r, Vec3::Z, 0.34, paint, 0.03));
    }
}

pub fn blade(p: &mut Vec<Part>, bone: usize, ends: [Vec3; 2], r: [f32; 2], paint: Paint) {
    p.push(fin(bone, ends, r, Vec3::Y, 0.34, paint, 0.03));
}

pub fn over(t: f32, from: f32, to: f32) -> f32 {
    TAU * ramp(t, from, to)
}

pub fn dive(c: Cue, a: &mut Act, hop: f32, twist: f32) {
    plunge(c, a, hop);
    a.posture.roll = twist * ramp(c.t, 0.72, 1.25);
    a.posture.tail_curl = -0.12 * bump(c.t, 0.5, 1.1);
}

pub fn slip_in(c: Cue, a: &mut Act, twirl: f32) {
    let p = &mut a.posture;
    p.den = hold(c.t, [0.0, 0.40, 1.65, 2.05]);
    p.lift = 0.08 * bump(c.t, 0.35, 0.95);
    p.sink = (c.tall + 0.75) * ramp(c.t, 0.70, 1.55);
    p.yaw = twirl * ramp(c.t, 0.45, 1.45);
    p.roll = 0.12 * wave(c.t, 2.5) * hold(c.t, [0.5, 0.7, 1.2, 1.5]);
    p.look = 1.0 - ramp(c.t, 0.4, 0.7);
    a.scatter = (0.8..1.35).contains(&c.t).then_some(Glyph::Bubble);
    a.snap = 2.8;
}

pub fn rise(c: Cue, a: &mut Act, twirl: f32) {
    pop_up(c, a);
    a.posture.yaw = twirl * (1.0 - ramp(c.t, 1.10, 1.60));
    a.posture.tuck = 0.0;
    a.scatter = (1.10..1.40).contains(&c.t).then_some(Glyph::Bubble);
}

pub fn lie_down(p: &mut Posture, t: f32, tilt: f32) {
    let down = ramp(t, 0.0, 1.4);
    p.settle = down;
    p.roll = tilt * down;
    p.tail_drop = 0.4 * down;
    p.head_pitch = 0.10 * down;
}

pub fn wiggle(p: &mut Posture, t: f32, hz: f32, much: f32) {
    p.bend_yaw = 0.30 * wave(t, hz) * much;
    p.tail_sway = 0.20 * wave(t - 0.22 / hz, hz) * much;
    p.head_roll = -0.12 * wave(t, hz) * much;
}
