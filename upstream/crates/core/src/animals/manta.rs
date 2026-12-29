use super::duck::wings;
use super::sea::*;
use super::*;
use glam::{vec2, vec3};

pub const SWIM: Swim = Swim {
    stroke: Stroke::Soar,
    speed: 3.2,
    push: 4.6,
    turn: 3.6,
    beat: 1.0,
    reach: 0.62,
    prone: 0.0,
    fins: 1.0,
};

pub fn blueprint() -> Blueprint {
    let f = Hull {
        head: [vec3(0.165, 0.0, 0.410), vec3(0.145, 0.170, 0.115)],
        thorax: [vec3(0.050, 0.0, 0.410), vec3(0.190, 0.190, 0.115)],
        belly: [vec3(-0.060, 0.0, 0.410), vec3(0.180, 0.160, 0.105)],
        rump: [vec3(-0.170, 0.0, 0.410), vec3(0.120, 0.090, 0.075)],
        throat: 0.120,
        tail: [vec3(-0.250, 0.0, 0.410), vec3(-0.600, 0.0, 0.400)],
        curl: vec2(0.03, 0.02),
        wing: Some(Wing {
            root: vec3(0.020, 0.130, 0.410),
            bones: [0.135, 0.130, 0.115],
            folded: Wing::SPREAD,
        }),
    }
    .frame();
    let mut p = sleek(&f);
    f.tail_parts([0.040, 0.030, 0.024, 0.020, 0.018, 0.016], [Paint::Fur; 5], 1.0, &mut p);
    both(&mut p, [EAR_L, EAR_R], |bone, s| {
        let ends = [vec3(0.215, 0.155 * s, 0.400), vec3(0.315, 0.180 * s, 0.380)];
        fin(bone, ends, [0.046, 0.032], vec3(0.0, 1.0, 0.0), 0.7, Paint::Fur, 0.03)
    });
    wings(&f, [0.170, 0.135, 0.090, 0.036], 0.26, Paint::Fur, &mut p);
    let b = f.finish(
        p,
        Nature {
            face: Face { ..fish_face(38.0, 16.0, -12.0) },
            coats: COATS,
            gait: DRIFTER,
            temperament: Temperament { sleepy: 0.4, wag: 0.2, floppy: 0.2 },
            voice_hz: 260.0,
        },
    );
    Blueprint { ear: vec3(0.215, 0.145, 0.400), ..b }.swimming(SWIM)
}

const COATS: &[Coat] = &[
    coat("reef", [0x7C93C4, 0xFBFDFF, 0x5F76A8, 0xF7C9C0], Pattern::Manta),
    coat("midnight", [0x6B6C93, 0xF6F4FF, 0x545579, 0xF7C9C0], Pattern::Manta),
    coat("pink", [0xF2AFC0, 0xFFF8F6, 0xD98AA2, 0xF7C9C0], Pattern::Manta),
];

const SOAR: Mood = Mood::Trick(0);
const WAVE: Mood = Mood::Trick(1);
const TWIRL: Mood = Mood::Trick(2);
const HUG: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Manta ray",
    ground: "#86b8e2",
    grip: Grip::Belly,
    den: Den { kind: Kind::Pond, wide: 0.42 },
    moves: &[
        Move::new(SOAR, "Soar on the spot", 4.0).seen(0.9),
        Move::new(WAVE, "Wave a wing", 2.6).heard(Sound::Greet).seen(0.4),
        Move::new(TWIRL, "Twirl like a leaf", 3.2).heard(Sound::Happy).seen(0.6),
        Move::new(HUG, "Give a big hug", 3.2).heard(Sound::Happy).seen(0.3),
        Move::new(Mood::Play, "Loop the loop", 2.8).heard(Sound::Play).seen(1.1),
        Move::new(Mood::Nap, "Lie flat on the sand", f32::INFINITY).seen(0.6),
        Move::new(Mood::Happy, "Flutter", 2.8).heard(Sound::Happy).seen(0.5),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            p.pitch = 0.05 * wave(t, 0.20);
            p.roll = 0.08 * wave(t, 0.14);
            p.ear_pitch = [0.20 * wave(t, 0.4), 0.20 * wave(t + 0.4, 0.4)];
        }
        Mood::Nap => {
            let down = ramp(t, 0.0, 1.6);
            p.settle = down;
            p.wings = [-0.10 * down; 2];
            p.tips = [-0.05 * down + 0.05 * wave(t, 0.2) * down; 2];
            p.tail_drop = 0.6 * down;
        }
        SOAR => {
            let go = hold(t, [0.1, 0.6, 3.3, 3.9]);
            p.wings = [0.55 * wave(t, 0.85) * go; 2];
            p.tips = [0.70 * wave(t - 0.24, 0.85) * go; 2];
            p.lift = (0.14 - 0.07 * wave(t - 0.05, 0.85)) * go;
            p.pitch = -0.10 * go;
        }
        WAVE => {
            let up = hold(t, [0.1, 0.6, 2.0, 2.5]);
            p.yaw = -0.6 * up;
            p.roll = -0.26 * up;
            p.wings = [0.10 * up, (0.45 + 0.15 * wave(t, 1.8)) * up];
            p.tips = [0.0, (0.45 + 0.55 * wave(t - 0.12, 1.8)) * up];
            p.lift = 0.08 * up;
            a.eyes = if up > 0.6 { Eyes::Happy } else { Eyes::Open };
        }
        TWIRL => {
            let go = hold(t, [0.1, 0.5, 2.5, 3.0]);
            p.yaw = 2.0 * over(t, 0.2, 2.9);
            p.roll = -0.30 * go;
            p.wings = [0.30 * go; 2];
            p.tips = [0.35 * go; 2];
            p.lift = 0.22 * bump(t, 0.1, 3.0);
            p.look = 1.0 - go;
            a.eyes = if go > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.0;
        }
        HUG => {
            let up = hold(t, [0.2, 0.8, 2.3, 3.0]);
            p.pitch = -1.05 * up;
            p.head_pitch = 0.80 * up;
            p.lift = 0.10 * up;
            p.wings = [-0.55 * up; 2];
            p.tips = [(-1.15 - 0.10 * wave(t, 1.5)) * up; 2];
            p.look = 1.0 - up;
            a.eyes = if up > 0.6 { Eyes::Happy } else { Eyes::Open };
        }
        Mood::Play => {
            let go = bump(t, 0.2, 2.5);
            p.pitch = -over(t, 0.3, 2.3);
            p.lift = 0.42 * go;
            p.wings = [0.30 * wave(t, 1.3) * go; 2];
            p.tips = [0.45 * wave(t - 0.15, 1.3) * go; 2];
            p.look = 1.0 - hold(t, [0.1, 0.4, 2.2, 2.6]);
            a.drift = 0.8 * go;
            a.eyes = Eyes::Happy;
            a.snap = 2.2;
        }
        Mood::Hide => dive(c, a, 0.24, 0.0),
        Mood::Emerge => rise(c, a, 0.5),
        _ => {
            p.wings = [0.30 * wave(t, 2.2); 2];
            p.tips = [0.50 * wave(t - 0.09, 2.2); 2];
            p.lift = 0.06 - 0.03 * wave(t, 2.2);
            p.roll = 0.14 * wave(t, 1.1);
            p.ear_pitch = [0.3 * wave(t, 2.2); 2];
            a.eyes = Eyes::Happy;
            a.snap = 2.4;
        }
    }
}
