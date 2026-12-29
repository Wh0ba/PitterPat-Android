use super::duck::wings;
use super::sea::*;
use super::*;
use glam::{vec2, vec3};

pub const SWIM: Swim = Swim {
    stroke: Stroke::Soar,
    speed: 2.7,
    push: 3.8,
    turn: 3.0,
    beat: 0.95,
    reach: 0.60,
    prone: 0.0,
    fins: 0.75,
};

pub fn blueprint() -> Blueprint {
    let f = Hull {
        head: [vec3(0.300, 0.0, 0.430), vec3(0.150, 0.150, 0.138)],
        thorax: [vec3(0.080, 0.0, 0.385), vec3(0.140, 0.180, 0.095)],
        belly: [vec3(-0.040, 0.0, 0.400), vec3(0.245, 0.225, 0.150)],
        rump: [vec3(-0.170, 0.0, 0.375), vec3(0.115, 0.130, 0.080)],
        throat: 0.078,
        tail: [vec3(-0.250, 0.0, 0.360), vec3(-0.330, 0.0, 0.345)],
        curl: vec2(0.0, 0.0),
        wing: Some(Wing {
            root: vec3(0.100, 0.165, 0.365),
            bones: [0.095, 0.095, 0.080],
            folded: [vec3(-0.10, 0.90, -0.45), vec3(-0.80, 0.70, -0.35), vec3(-1.0, 0.45, -0.20)],
        }),
    }
    .frame();
    let mut p = f.trunk();
    for i in [0, 2] {
        p[i].paint = Paint::Light;
    }
    p[1].k = 0.02;
    p[3].k = 0.05;
    f.tail_parts([0.036, 0.030, 0.026, 0.022, 0.018, 0.014], [Paint::Fur; 5], 1.0, &mut p);
    flat_fins(
        &mut p,
        TAIL,
        [vec3(-0.190, 0.120, 0.345), vec3(-0.330, 0.190, 0.330)],
        [0.050, 0.044],
        Paint::Fur,
    );
    wings(&f, [0.056, 0.060, 0.056, 0.034], 0.36, Paint::Fur, &mut p);
    f.finish(
        p,
        Nature {
            face: fish_face(42.0, 10.0, -20.0),
            coats: COATS,
            gait: DRIFTER,
            temperament: Temperament { sleepy: 0.7, wag: 0.1, floppy: 0.0 },
            voice_hz: 240.0,
        },
    )
    .swimming(SWIM)
}

const COATS: &[Coat] = &[
    coat("green", [0xB5D6A6, 0xF6F3D8, 0x6E9A7C, 0x93B98A], Pattern::Scutes),
    coat("hawksbill", [0xE6CFA2, 0xFBF1D9, 0xA27C62, 0xD29F72], Pattern::Scutes),
    coat("lagoon", [0xA8D8D2, 0xF3FAEF, 0x5F97A0, 0x84BFC2], Pattern::Scutes),
];

const WAVE: Mood = Mood::Trick(0);
const SPIN: Mood = Mood::Trick(1);
const BREATH: Mood = Mood::Trick(2);
const GRAZE: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Sea turtle",
    ground: "#83d0cf",
    grip: Grip::Belly,
    den: Den { kind: Kind::Pond, wide: 0.42 },
    moves: &[
        Move::new(WAVE, "Wave a flipper", 2.8).heard(Sound::Greet).seen(0.5),
        Move::new(SPIN, "Spin on its shell", 3.4).heard(Sound::Happy).seen(0.7),
        Move::new(BREATH, "Come up for air", 3.6).seen(0.8),
        Move::new(GRAZE, "Nibble the seagrass", 3.8).seen(1.0),
        Move::new(Mood::Play, "Ride the current", 2.8).heard(Sound::Play).seen(1.1),
        Move::new(Mood::Nap, "Tuck in for a nap", f32::INFINITY).seen(0.8),
        Move::new(Mood::Happy, "Paddle on the spot", 2.8).heard(Sound::Happy).seen(0.4),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            p.roll = 0.06 * wave(t, 0.19);
            p.head_yaw = 0.18 * wave(t, 0.12);
            p.neck = -0.12 * sometimes(t, 0.10, 0.4);
        }
        Mood::Nap => {
            lie_down(p, t, 0.0);
            p.reach = -0.45 * ramp(t, 0.3, 1.6);
            p.wings = [-0.12 * ramp(t, 0.0, 1.4); 2];
        }
        WAVE => {
            let up = hold(t, [0.1, 0.6, 2.2, 2.7]);
            p.yaw = -0.6 * up;
            p.roll = -0.22 * up;
            p.wings = [0.0, (0.80 + 0.35 * wave(t, 1.6)) * up];
            p.tips = [0.0, 0.55 * wave(t - 0.1, 1.6) * up];
            p.spread = [0.0, up];
            p.head_roll = -0.15 * up;
            a.eyes = if up > 0.6 { Eyes::Happy } else { Eyes::Open };
        }
        SPIN => {
            let up = hold(t, [0.1, 0.7, 2.6, 3.2]);
            p.settle = up;
            p.roll = PI * up;
            p.yaw = 2.0 * over(t, 0.7, 2.7);
            p.wings = [(0.35 + 0.20 * wave(t, 2.2)) * up; 2];
            p.spread = [up; 2];
            p.look = 1.0 - up;
            p.head_pitch = 0.30 * up;
            a.eyes = if up > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.0;
        }
        BREATH => {
            let up = hold(t, [0.2, 1.1, 2.4, 3.3]);
            p.lift = 0.30 * up;
            p.pitch = -0.50 * up;
            p.neck = -0.25 * up;
            p.reach = 0.35 * up;
            p.head_pitch = -0.20 * up;
            p.mouth = 0.7 * bump(t, 1.2, 2.0);
            p.wings = [0.35 * wave(t, 0.9) * up; 2];
            p.look = 1.0 - up;
        }
        GRAZE => {
            let down = hold(t, [0.2, 0.9, 3.0, 3.6]);
            p.pitch = 0.42 * down;
            p.head_pitch = (0.40 + 0.08 * wave(t, 1.7)) * down;
            p.reach = 0.40 * down;
            p.mouth = 0.35 * wave(t, 1.7).max(0.0) * down;
            p.look = 1.0 - down;
            p.settle = 0.5 * down;
        }
        Mood::Play => {
            let go = bump(t, 0.1, 2.6);
            p.lift = 0.30 * go;
            p.roll = 0.75 * wave(t, 0.55) * go;
            p.yaw = 0.55 * wave(t + 0.2, 0.55) * go;
            p.pitch = -0.20 * wave(t, 0.8) * go;
            p.wings = [0.25 * go; 2];
            p.spread = [go; 2];
            a.drift = 1.0 * go;
            a.eyes = Eyes::Happy;
            a.snap = 1.8;
        }
        Mood::Hide => dive(c, a, 0.18, 0.3),
        Mood::Emerge => {
            rise(c, a, -0.3);
            a.posture.reach = -0.5 * (1.0 - ramp(t, 1.2, 1.7));
        }
        _ => {
            let row = wave(t, 1.8);
            p.wings = [0.50 * row, -0.50 * row];
            p.tips = [0.40 * wave(t - 0.1, 1.8), -0.40 * wave(t - 0.1, 1.8)];
            p.roll = 0.12 * row;
            p.head_roll = -0.18 * row;
            p.lift = 0.05 * row.abs();
            p.spread = [0.6; 2];
            a.eyes = Eyes::Happy;
            a.snap = 2.4;
        }
    }
}
