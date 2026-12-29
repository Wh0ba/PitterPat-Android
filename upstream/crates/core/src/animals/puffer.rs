use super::duck::wings;
use super::sea::*;
use super::*;
use glam::{vec2, vec3};

pub const SWIM: Swim = Swim {
    stroke: Stroke::Flutter,
    speed: 2.5,
    push: 5.0,
    turn: 5.0,
    beat: 4.2,
    reach: 0.40,
    prone: 0.0,
    fins: 0.6,
};

pub fn blueprint() -> Blueprint {
    let f = Hull {
        head: [vec3(0.090, 0.0, 0.420), vec3(0.205, 0.215, 0.185)],
        thorax: [vec3(-0.010, 0.0, 0.405), vec3(0.200, 0.205, 0.190)],
        belly: [vec3(-0.090, 0.0, 0.405), vec3(0.175, 0.170, 0.165)],
        rump: [vec3(-0.190, 0.0, 0.415), vec3(0.100, 0.090, 0.090)],
        throat: 0.190,
        tail: [vec3(-0.255, 0.0, 0.420), vec3(-0.420, 0.0, 0.425)],
        curl: vec2(0.0, 0.0),
        wing: Some(Wing {
            root: vec3(-0.010, 0.180, 0.400),
            bones: [0.045, 0.045, 0.035],
            folded: [vec3(-0.70, 0.80, 0.05); 3],
        }),
    }
    .frame();
    let mut p = sleek(&f);
    f.tail_parts([0.052, 0.044, 0.048, 0.060, 0.066, 0.056], [Paint::Fur; 5], 0.42, &mut p);
    blade(
        &mut p,
        LUMBAR,
        [vec3(-0.150, 0.0, 0.550), vec3(-0.215, 0.0, 0.600)],
        [0.046, 0.034],
        Paint::Accent,
    );
    wings(&f, [0.040, 0.054, 0.058, 0.046], 0.36, Paint::Accent, &mut p);
    f.finish(
        p,
        Nature {
            face: fish_face(42.0, 14.0, -8.0),
            coats: COATS,
            gait: DRIFTER,
            temperament: Temperament { sleepy: 0.5, wag: 0.4, floppy: 0.0 },
            voice_hz: 610.0,
        },
    )
    .swimming(SWIM)
}

const COATS: &[Coat] = &[
    coat("sandy", [0xF2D79A, 0xFFFCF0, 0xB98F68, 0xFBE7B8], Pattern::Spots),
    coat("lime", [0xCFE394, 0xFCFDEC, 0x8FAE66, 0xE9F2B8], Pattern::Spots),
    coat("sky", [0xA3CDF0, 0xFAFDFF, 0x6C97C4, 0xC9E4F8], Pattern::Spots),
];

const SULK: Mood = Mood::Trick(0);
const HOVER: Mood = Mood::Trick(1);
const SPIT: Mood = Mood::Trick(2);
const TOPPLE: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Pufferfish",
    ground: "#8ed0e4",
    grip: Grip::Wriggle,
    den: Den { kind: Kind::Pond, wide: 0.36 },
    moves: &[
        Move::new(SULK, "Sulk", 3.2).seen(0.9),
        Move::new(HOVER, "Hover like a helicopter", 3.4).seen(0.6),
        Move::new(SPIT, "Spit some water", 2.2).heard(Sound::Call).seen(0.7),
        Move::new(TOPPLE, "Puff up and topple over", 3.8).heard(Sound::Greet).seen(0.6),
        Move::new(Mood::Play, "Puff up", 3.0).heard(Sound::Play).seen(0.4),
        Move::new(Mood::Nap, "Snooze on the sand", f32::INFINITY).seen(0.7),
        Move::new(Mood::Happy, "Jiggle", 2.8).heard(Sound::Happy).seen(0.3),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            p.yaw = 0.16 * wave(t, 0.14);
            p.lift = 0.02 * wave(t, 0.38);
            p.stretch = 1.0 + 0.02 * wave(t, 0.38);
        }
        Mood::Nap => {
            lie_down(p, t, 0.18);
            p.stretch = 1.0 - 0.06 * ramp(t, 0.0, 1.4);
        }
        SULK => {
            let go = hold(t, [0.1, 0.6, 2.6, 3.1]);
            p.yaw = 1.1 * go;
            p.head_pitch = 0.26 * go;
            p.lift = -0.05 * go;
            p.look = 1.0 - go;
            p.stretch = 1.0 - 0.05 * bump(t, 1.4, 2.0);
            a.eyes = if (0.6..2.2).contains(&t) { Eyes::Asleep } else { Eyes::Open };
        }
        HOVER => {
            let go = hold(t, [0.1, 0.5, 2.8, 3.3]);
            p.lift = (0.26 + 0.03 * wave(t, 1.2)) * go;
            p.yaw = over(t, 0.6, 2.8);
            p.pitch = -0.12 * go;
            p.look = 1.0 - go;
            flap(p, go, 0.45 * wave(t, 4.2) * go);
            a.snap = 2.6;
        }
        SPIT => {
            let ready = hold(t, [0.1, 0.6, 0.8, 0.9]);
            let spit = bump(t, 0.85, 1.35);
            p.pitch = -0.30 * ready - 0.10 * spit;
            p.stretch = 1.0 - 0.08 * ready + 0.08 * spit;
            p.mouth = 0.9 * spit;
            p.reach = 0.14 * spit;
            a.drift = -0.5 * spit;
            a.scatter = (spit > 0.3).then_some(Glyph::Bubble);
            a.eyes = if t > 1.4 && t < 2.0 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.2;
        }
        TOPPLE => {
            let big = hold(t, [0.2, 0.6, 3.0, 3.5]);
            let over = hold(t, [0.9, 1.7, 2.6, 3.2]);
            p.prop = big;
            p.lift = 0.10 * big;
            p.roll = (2.6 + 0.18 * wave(t, 1.2)) * over;
            p.look = 1.0 - big;
            flap(p, big, 0.4 * wave(t, 3.2) * big);
            a.eyes = if over > 0.5 { Eyes::Asleep } else { Eyes::Open };
            a.snap = 2.2;
        }
        Mood::Play => {
            let big = hold(t, [0.25, 0.55, 2.2, 2.7]);
            p.prop = big * (1.0 + 0.04 * wave(t, 1.8));
            p.lift = (0.14 + 0.03 * wave(t, 0.9)) * big;
            p.look = 1.0 - 0.6 * big;
            p.mouth = 0.6 * bump(t, 0.05, 0.4) + 0.5 * bump(t, 2.2, 2.8);
            flap(p, big, 0.45 * wave(t, 3.6) * big);
            p.roll = 0.10 * wave(t, 1.1) * big;
            a.eyes = if big > 0.9 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.8;
        }
        Mood::Hide => dive(c, a, 0.16, 1.4),
        Mood::Emerge => rise(c, a, -0.4),
        _ => {
            let beat = wave(t, 2.0);
            p.roll = 0.18 * beat;
            p.stretch = 1.0 + 0.05 * wave(t, 4.0);
            p.lift = 0.05 * beat.abs();
            flap(p, 1.0, 0.45 * wave(t, 4.0));
            p.tail_sway = 0.16 * beat;
            a.eyes = Eyes::Happy;
            a.snap = 2.8;
        }
    }
}
