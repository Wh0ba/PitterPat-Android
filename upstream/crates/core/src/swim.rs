use crate::anatomy::side;
use crate::flesh::Spring;
use crate::rig::Pose;
use glam::{Vec2, Vec3};
use std::f32::consts::{PI, TAU};

const COASTS: f32 = 1.5;
const STOPS: f32 = 3.4;
const SLIPS: f32 = 5.0;
const EASES: f32 = 9.0;
const STREAMS: f32 = 14.0;
const IDLES: f32 = 0.16;
const GRAVITY: f32 = 9.0;
const STEEPEST: f32 = 0.7;
const SQUEEZE: f32 = 0.38;
const SPRINT: f32 = 1.6;
const WHIPS: f32 = 13.0;
const PRIMES: f32 = 2.6;

pub const ARMS: usize = 8;
pub const ARM_BONES: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stroke {
    Sweep,
    Slither,
    Pump,
    Soar,
    Jet,
    Flutter,
}

#[derive(Clone, Copy, Debug)]
pub struct Swim {
    pub stroke: Stroke,
    pub speed: f32,
    pub push: f32,
    pub turn: f32,
    pub beat: f32,
    pub reach: f32,
    pub prone: f32,
    pub fins: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Arm {
    pub at: [Vec3; ARM_BONES + 1],
}

impl Arm {
    pub fn radial(root: Vec3, long: f32, out: [f32; ARM_BONES]) -> Arm {
        let mut at = [root; ARM_BONES + 1];
        for i in 0..ARM_BONES {
            at[i + 1] = at[i] + slant(root, out[i]) * long / ARM_BONES as f32;
        }
        Arm { at }
    }

    pub fn splay(&self) -> f32 {
        ((self.at[1] - self.at[0]).angle_between(Vec3::NEG_Z) - 0.5).max(0.0)
    }

    pub fn across(&self) -> Vec3 {
        self.at[0].with_z(0.0).cross(Vec3::Z).normalize_or(Vec3::Y)
    }

    pub fn bend(&self, open: f32, curl: f32) -> [Vec3; ARM_BONES + 1] {
        let mut at = self.at;
        for i in 0..ARM_BONES {
            let bone = self.at[i + 1] - self.at[i];
            let turn = glam::Quat::from_axis_angle(self.across(), open + curl * i as f32);
            at[i + 1] = at[i] + turn * bone;
        }
        at
    }
}

fn slant(root: Vec3, out: f32) -> Vec3 {
    let (s, c) = out.sin_cos();
    root.with_z(0.0).normalize_or(Vec3::X) * s - Vec3::Z * c
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Wish {
    pub course: Option<f32>,
    pub speed: f32,
    pub zest: f32,
    pub tied: Option<Vec2>,
}

#[derive(Clone, Copy)]
pub struct Swimmer {
    pub velocity: Vec2,
    pub spin: f32,
    pub bank: Spring,
    pub nose: Spring,
    pub effort: f32,
    pub phase: f32,
    pub sleek: f32,
    kicking: bool,
}

impl Swimmer {
    pub const STILL: Swimmer = Swimmer {
        velocity: Vec2::ZERO,
        spin: 0.0,
        bank: Spring { at: 0.0, speed: 0.0 },
        nose: Spring { at: 0.0, speed: 0.0 },
        effort: IDLES,
        phase: 0.0,
        sleek: 0.0,
        kicking: true,
    };

    pub fn drop_anchor(&mut self) {
        self.velocity = Vec2::ZERO;
        self.spin = 0.0;
    }

    pub fn squeeze(&self) -> f32 {
        let t = self.phase.fract();
        if t < SQUEEZE {
            (1.0 - (PI * t / SQUEEZE).cos()) * 0.5
        } else {
            (1.0 + (PI * (t - SQUEEZE) / (1.0 - SQUEEZE)).cos()) * 0.5
        }
    }

    pub fn tick(&mut self, s: &Swim, heading: f32, wish: Wish, dt: f32) -> f32 {
        let zest = wish.zest.max(0.3);
        let off = wish.course.map_or(0.0, |c| wrap(c - heading));
        let quick = zest.max(1.0);
        let whip = (s.turn * quick).min(WHIPS);
        let spin = (off * 5.0 * quick).clamp(-whip, whip);
        self.spin += (spin - self.spin) * (1.0 - (-dt * EASES * quick).exp());
        if wish.course.is_some() && off.abs() < self.spin.abs() * dt {
            self.spin = off / dt;
        }
        let heading = wrap(heading + self.spin * dt);
        let along = Vec2::from_angle(heading);
        let was = self.velocity.length();
        match wish.tied {
            Some(tied) => self.velocity = tied,
            None => self.push(s, along, off, &wish, zest, dt),
        }
        let speed = self.velocity.length();
        let share = (speed / s.speed).min(SPRINT);
        self.sleek += (share.min(1.0) - self.sleek) * (1.0 - (-dt * STREAMS).exp());
        let gained = ((speed - was) / dt).clamp(-12.0, 12.0);
        let hard = IDLES + 0.72 * share + 0.05 * gained.max(0.0) + 0.05 * self.spin.abs();
        let wanted =
            if self.kicking || speed < s.speed * 0.3 { hard.min(1.15) } else { IDLES + 0.18 * share };
        self.effort += (wanted - self.effort) * (1.0 - (-dt * 6.0).exp());
        let caught_out = s.stroke == Stroke::Jet && wish.course.is_some() && speed < wish.speed * 0.45;
        let primes = if caught_out && self.phase.fract() > SQUEEZE { PRIMES } else { 1.0 };
        self.phase = (self.phase + s.beat * (0.34 + 0.66 * self.effort) * primes * dt) % 64.0;
        let lean = (self.spin * speed * 0.42 / GRAVITY).atan().clamp(-STEEPEST, STEEPEST);
        self.bank.pull(lean, 9.0, 0.85, dt);
        self.nose.pull((gained * 0.018).clamp(-0.16, 0.16), 8.0, 0.85, dt);
        heading
    }

    fn push(&mut self, s: &Swim, along: Vec2, off: f32, wish: &Wish, zest: f32, dt: f32) {
        let ahead = self.velocity.dot(along);
        let slip = self.velocity - along * ahead;
        let goal = if wish.course.is_some() { wish.speed * off.cos().max(0.0).powf(1.4) } else { 0.0 };
        if ahead > goal * 1.03 {
            self.kicking = false;
        } else if ahead < goal * 0.86 {
            self.kicking = true;
        }
        let beat = if s.stroke == Stroke::Jet {
            let t = self.phase.fract();
            if t < SQUEEZE { 2.3 * (PI * t / SQUEEZE).sin() } else { 0.0 }
        } else {
            1.0
        };
        let ahead = if goal > ahead {
            let push = s.push * zest * zest.max(1.0) * beat;
            let push = if self.kicking || goal > s.speed { push } else { 0.0 };
            let drag = if push > 0.0 { 0.0 } else { (goal * 0.84 - ahead).min(0.0) * 0.35 * dt };
            (ahead + push * dt + drag).min(goal * 1.05)
        } else {
            let rate = if goal < s.speed * 0.25 { STOPS } else { COASTS };
            goal + (ahead - goal) * (-dt * rate * zest.max(1.0)).exp()
        };
        self.velocity = along * ahead + slip * (-dt * SLIPS * zest.max(1.0)).exp();
    }

    pub fn wave(&self, s: &Swim, pose: &mut Pose, much: f32) {
        let at = self.phase * TAU;
        let far = s.reach * (0.22 + 0.78 * self.effort) * much;
        let [first, more, lag] =
            if s.stroke == Stroke::Slither { [0.70, 0.10, 1.05] } else { [0.35, 0.24, 0.65] };
        let links = |i: usize| (first + more * i as f32, at - lag * (i as f32 + 1.0));
        let turning = (self.spin * 0.10).clamp(-0.42, 0.42) * much;
        pose.bend.y += turning;
        for link in &mut pose.tail {
            link.y -= turning * 0.45;
        }
        match s.stroke {
            Stroke::Sweep | Stroke::Slither => {
                pose.bend.y += 0.30 * far * at.sin();
                for (i, link) in pose.tail.iter_mut().enumerate() {
                    let (share, late) = links(i);
                    link.y += far * share * late.sin();
                }
                let fold = 1.0 - 0.55 * (1.0 - s.fins) * self.effort.min(1.0) * much;
                for (i, wing) in pose.wings.iter_mut().enumerate() {
                    wing.x +=
                        0.16 * (at * 0.5 + i as f32 * 1.4).sin() * fold * much - self.bank.at * 0.3 * side(i);
                    wing.y *= fold;
                }
            }
            Stroke::Pump => {
                pose.bend.x += 0.26 * far * at.sin();
                for (i, link) in pose.tail.iter_mut().enumerate() {
                    let (share, late) = links(i);
                    link.x += far * share * late.sin();
                }
                for (i, wing) in pose.wings.iter_mut().enumerate() {
                    wing.x += 0.10 * (at + 0.8).sin() * much - self.bank.at * 0.35 * side(i);
                }
            }
            Stroke::Soar => {
                for (i, wing) in pose.wings.iter_mut().enumerate() {
                    wing.x += far * at.sin() - self.bank.at * 0.25 * side(i);
                }
                pose.tips.iter_mut().for_each(|t| *t += far * 1.1 * (at - 1.25).sin());
                pose.position.z -= 0.05 * far * at.sin();
            }
            Stroke::Jet => {
                let shut = self.squeeze();
                let (thin, lag) = (far * (shut - 0.4), far * (self.squeeze() - 0.5));
                pose.stretch *= 1.0 + 0.16 * thin;
                for (i, arm) in pose.arms.iter_mut().enumerate() {
                    let ripple = (at + i as f32 * TAU * 0.375).sin();
                    arm.x += -0.55 * lag + 0.05 * ripple * much;
                    arm.y += 0.34 * lag + 0.07 * (at - 0.9 + i as f32 * TAU * 0.375).sin() * much;
                }
            }
            Stroke::Flutter => {
                for wing in &mut pose.wings {
                    wing.x += far * at.sin();
                }
                for (i, link) in pose.tail.iter_mut().enumerate() {
                    let (share, late) = links(i);
                    link.y += far * 0.25 * share * (late * 0.5).sin();
                }
            }
        }
    }
}

fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec2;

    const DT: f32 = 1.0 / 60.0;
    const FISH: Swim = Swim {
        stroke: Stroke::Sweep,
        speed: 3.4,
        push: 7.0,
        turn: 5.0,
        beat: 2.4,
        reach: 0.5,
        prone: 0.0,
        fins: 0.5,
    };
    const SQUID: Swim = Swim { stroke: Stroke::Jet, beat: 1.2, ..FISH };

    fn ahead(speed: f32) -> Wish {
        Wish { course: Some(0.0), speed, zest: 1.0, tied: None }
    }

    #[test]
    fn it_gathers_speed_and_glides_to_a_stop() {
        for s in [FISH, SQUID] {
            let mut fish = Swimmer::STILL;
            for _ in 0..120 {
                fish.tick(&s, 0.0, ahead(s.speed), DT);
            }
            let fast = fish.velocity.x;
            assert!(fast > s.speed * 0.75 && fast < s.speed * 1.1, "{:?} swims at {fast}", s.stroke);
            fish.tick(&s, 0.0, Wish::default(), DT);
            assert!(fish.velocity.x > fast * 0.85, "{:?} stops dead", s.stroke);
            for _ in 0..180 {
                fish.tick(&s, 0.0, Wish::default(), DT);
            }
            assert!(fish.velocity.length() < 0.05, "{:?} never stops", s.stroke);
        }
    }

    #[test]
    fn it_swims_where_its_nose_points() {
        let (mut fish, mut heading) = (Swimmer::STILL, 0.0);
        for i in 0..240 {
            let course = if i < 90 { 0.0 } else { 2.6 };
            heading = fish.tick(&FISH, heading, Wish { course: Some(course), ..ahead(3.4) }, DT);
            let v = fish.velocity;
            let slip = Vec2::from_angle(heading).perp_dot(v).abs();
            assert!(slip < 1.1, "it slides sideways at {slip}");
        }
        assert!(wrap(heading - 2.6).abs() < 0.02);
    }

    #[test]
    fn it_beats_harder_when_it_goes_faster_and_banks_into_a_turn() {
        let mut fish = Swimmer::STILL;
        for _ in 0..120 {
            fish.tick(&FISH, 0.0, Wish::default(), DT);
        }
        let calm = fish.effort;
        let mut hardest = 0.0f32;
        for _ in 0..60 {
            fish.tick(&FISH, 0.0, ahead(3.4), DT);
            hardest = hardest.max(fish.effort);
        }
        assert!(hardest > calm * 3.0, "{calm} {hardest}");
        let (mut heading, mut bank) = (0.0, 0.0f32);
        for _ in 0..40 {
            heading = fish.tick(&FISH, heading, Wish { course: Some(1.5), ..ahead(3.4) }, DT);
            bank = bank.max(fish.bank.at);
        }
        assert!((0.1..STEEPEST + 0.1).contains(&bank), "{bank}");
    }

    #[test]
    fn a_leash_yanked_about_never_flips_it() {
        let (mut fish, mut heading) = (Swimmer::STILL, 0.0);
        for i in 0..600 {
            let tied = Vec2::from_angle(i as f32 * 0.7) * if i % 9 == 0 { 2000.0 } else { 3.0 };
            let wish = Wish { course: Some(tied.to_angle()), speed: 3.0, zest: 25.0, tied: Some(tied) };
            heading = fish.tick(&FISH, heading, wish, DT);
            assert!(fish.bank.at.abs() < 1.0 && fish.nose.at.abs() < 0.4 && fish.effort < 1.4);
        }
    }

    #[test]
    fn arms_keep_their_length_however_they_curl() {
        let arm = Arm::radial(vec2(0.1, 0.1).extend(0.3), 0.3, [0.9, 1.2, 1.5]);
        for (open, curl) in [(0.0, 0.0), (0.8, -0.6), (-0.7, 0.9)] {
            let at = arm.bend(open, curl);
            assert!(at.windows(2).all(|w| (w[0].distance(w[1]) - 0.1).abs() < 1e-4));
        }
        let wide = arm.bend(0.4, 0.0)[3];
        assert!(wide.truncate().length() > arm.at[3].truncate().length(), "opening closes it");
    }
}
