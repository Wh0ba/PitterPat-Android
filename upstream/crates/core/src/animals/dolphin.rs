use super::duck::wings;
use super::sea::*;
use super::*;
use glam::{vec2, vec3};

pub const SWIM: Swim = Swim {
    stroke: Stroke::Pump,
    speed: 4.3,
    push: 8.5,
    turn: 5.0,
    beat: 1.9,
    reach: 0.44,
    prone: 0.0,
    fins: 0.75,
};

pub fn blueprint() -> Blueprint {
    let f = Hull {
        head: [vec3(0.175, 0.0, 0.420), vec3(0.170, 0.170, 0.170)],
        thorax: [vec3(0.020, 0.0, 0.400), vec3(0.190, 0.165, 0.175)],
        belly: [vec3(-0.110, 0.0, 0.400), vec3(0.170, 0.128, 0.140)],
        rump: [vec3(-0.225, 0.0, 0.405), vec3(0.120, 0.084, 0.092)],
        throat: 0.155,
        tail: [vec3(-0.295, 0.0, 0.405), vec3(-0.530, 0.0, 0.390)],
        curl: vec2(-0.04, 0.02),
        wing: Some(Wing {
            root: vec3(0.050, 0.115, 0.315),
            bones: [0.070, 0.070, 0.055],
            folded: [vec3(-0.60, 0.75, -0.65); 3],
        }),
    }
    .frame();
    let mut p = sleek(&f);
    p.push(cone(HEAD, [vec3(0.290, 0.0, 0.385), vec3(0.450, 0.0, 0.372)], [0.070, 0.044], Paint::Fur, 0.030));
    f.tail_parts([0.066, 0.056, 0.046, 0.038, 0.032, 0.028], [Paint::Fur; 5], 0.85, &mut p);
    blade(&mut p, LUMBAR, [vec3(-0.080, 0.0, 0.520), vec3(-0.170, 0.0, 0.640)], [0.090, 0.036], Paint::Fur);
    flat_fins(
        &mut p,
        TAIL + 4,
        [vec3(-0.515, 0.020, 0.390), vec3(-0.605, 0.155, 0.388)],
        [0.064, 0.034],
        Paint::Fur,
    );
    wings(&f, [0.056, 0.052, 0.042, 0.026], 0.36, Paint::Fur, &mut p);
    f.finish(
        p,
        Nature {
            face: fish_face(48.0, 2.0, -25.0),
            coats: COATS,
            gait: DRIFTER,
            temperament: Temperament { sleepy: 0.2, wag: 0.6, floppy: 0.0 },
            voice_hz: 980.0,
        },
    )
    .swimming(SWIM)
}

const COATS: &[Coat] = &[
    coat("bottlenose", [0x9DB6D0, 0xFBFDFF, 0x7592B2, 0xF7C9C0], Pattern::Underside),
    coat("pink river", [0xF4BCC8, 0xFFF6F6, 0xD08DA0, 0xF7C9C0], Pattern::Underside),
    coat("dusky", [0x8E93B8, 0xF8F7FF, 0x696E98, 0xF7C9C0], Pattern::Underside),
];

const CHAT: Mood = Mood::Trick(0);
const TAIL_WALK: Mood = Mood::Trick(1);
const RING: Mood = Mood::Trick(2);
const WAVE: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Dolphin",
    ground: "#79c6e2",
    grip: Grip::Belly,
    den: Den { kind: Kind::Pond, wide: 0.38 },
    moves: &[
        Move::new(CHAT, "Click and whistle", 2.6).heard(Sound::Call).seen(0.5),
        Move::new(TAIL_WALK, "Walk on its tail", 3.4).heard(Sound::Play).seen(0.7),
        Move::new(RING, "Blow bubbles", 2.8).seen(0.8),
        Move::new(WAVE, "Wave a flipper", 2.6).heard(Sound::Greet).seen(0.4),
        Move::new(Mood::Play, "Leap and somersault", 2.0).heard(Sound::Play).seen(1.1),
        Move::new(Mood::Nap, "Doze near the surface", f32::INFINITY).seen(0.9),
        Move::new(Mood::Happy, "Nod and laugh", 2.8).heard(Sound::Happy).seen(0.5),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            p.pitch = 0.07 * wave(t, 0.33);
            p.head_roll = 0.26 * sometimes(t, 0.16, 0.4);
            p.lift = 0.02 * wave(t, 0.33);
        }
        Mood::Nap => {
            p.settle = 0.45 * ramp(t, 0.0, 1.6);
            p.roll = 0.30 * ramp(t, 0.0, 1.6) + 0.06 * wave(t, 0.14);
            p.pitch = 0.05;
            p.tail_pitch = -0.12;
        }
        CHAT => {
            let up = hold(t, [0.1, 0.3, 2.0, 2.5]);
            p.pitch = -0.35 * up;
            p.head_pitch = (-0.15 + 0.16 * wave(t, 3.2)) * up;
            p.mouth = (0.45 + 0.35 * wave(t, 6.0)) * up;
            p.look = 1.0 - 0.6 * up;
            a.snap = 2.8;
        }
        TAIL_WALK => {
            let up = hold(t, [0.2, 0.7, 2.6, 3.2]);
            p.pitch = -1.20 * up;
            p.head_pitch = 0.95 * up;
            p.lift = (0.24 + 0.05 * wave(t, 2.4)) * up;
            p.yaw = 0.35 * wave(t, 0.6) * up;
            p.tail_pitch = 0.25 * wave(t, 2.4) * up;
            p.look = 1.0 - up;
            flap(p, up, 0.35 * wave(t, 2.4) * up);
            p.mouth = 0.45 * up;
            a.drift = -0.55 * up;
            a.scatter = (up > 0.6).then_some(Glyph::Bubble);
            a.eyes = if up > 0.6 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.2;
        }
        RING => {
            let up = hold(t, [0.1, 0.5, 2.1, 2.6]);
            p.pitch = 0.30 * up;
            p.head_pitch = -0.30 * up;
            p.mouth = 0.55 * bump(t, 0.5, 2.0);
            p.roll = over(t, 1.7, 2.6);
            a.scatter = (0.5..1.7).contains(&t).then_some(Glyph::Bubble);
        }
        WAVE => {
            let up = hold(t, [0.1, 0.5, 2.0, 2.5]);
            p.yaw = -0.75 * up;
            p.roll = -0.28 * up;
            p.pitch = -0.30 * up;
            p.wings = [0.0, (0.95 + 0.50 * wave(t, 2.0)) * up];
            p.spread = [up; 2];
            p.lift = 0.05 * up;
            a.eyes = if up > 0.6 { Eyes::Happy } else { Eyes::Open };
        }
        Mood::Play => {
            let air = bump(t, 0.25, 1.60);
            p.lift = 0.62 * air;
            p.pitch = -over(t, 0.30, 1.50);
            p.bend_pitch = 0.40 * air;
            p.tail_curl = -0.12 * air;
            p.look = 1.0 - hold(t, [0.1, 0.3, 1.5, 1.8]);
            a.drift = 0.8 * bump(t, 0.2, 1.7);
            a.scatter = ((0.20..0.35).contains(&t) || (1.45..1.6).contains(&t)).then_some(Glyph::Bubble);
            a.eyes = if air > 0.3 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.0;
        }
        Mood::Hide => dive(c, a, 0.44, 0.0),
        Mood::Emerge => {
            rise(c, a, 0.0);
            a.posture.lift = 0.55 * bump(t, 1.12, 1.75);
        }
        _ => {
            let nod = wave(t, 2.0);
            p.pitch = -0.30;
            p.head_pitch = 0.26 * nod;
            p.mouth = 0.55 + 0.30 * wave(t, 4.0);
            flap(p, 0.6, 0.45 * nod);
            p.lift = 0.05 * nod.abs();
            a.eyes = Eyes::Happy;
            a.snap = 2.4;
        }
    }
}
