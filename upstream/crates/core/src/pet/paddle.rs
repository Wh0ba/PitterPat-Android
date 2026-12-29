use super::{ARRIVE, Pet, State, TICK, wave, wrap};
use crate::moves::{Act, Mood};
use crate::rig::Pose;
use crate::sim::Sim;
use crate::swim::{Arm, Swim, Wish};
use glam::{Quat, Vec2, Vec3, vec2};
use std::f32::consts::TAU;

const NOD: f32 = 0.55;
const BOBS: f32 = 0.016;
const TREADS: f32 = 0.085;
const DROOPS: f32 = 0.62;

impl Pet {
    pub(super) fn swims(&mut self, s: &Swim, act: &Act) {
        let wish = match self.state {
            State::Travel => self.make_for(s),
            State::Face(to) => Wish { course: Some(to), zest: self.zest(), ..Wish::default() },
            State::Gone | State::Act(Mood::Held | Mood::Fall | Mood::Tumble) => {
                self.swimmer.drop_anchor();
                Wish::default()
            }
            State::Act(_) => Wish::default(),
        };
        let tied = self.leash.taut.then_some(self.leash.velocity);
        let heading = self.swimmer.tick(s, self.sim.heading(), Wish { tied, ..wish }, TICK);
        let v = self.swimmer.velocity;
        let drift = Vec2::from_angle(heading) * act.drift;
        let at = self.sim.position + (v + drift).extend(0.0) * TICK;
        self.sim = Sim::new(&self.body, at, heading);
        self.sim.velocity = v.clamp_length_max(s.speed).extend(0.0);
        self.sim.spin = Vec3::Z * self.swimmer.spin;
    }

    fn make_for(&self, s: &Swim) -> Wish {
        let zest = self.zest();
        let Some(gap) = self.gap() else {
            return Wish { zest, ..Wish::default() };
        };
        let daze = self.daze.amount();
        let unsure = daze * (0.7 * wave(self.age, 0.45) + 0.4 * wave(self.age, 0.75));
        let hurry =
            if self.thrill > 0.0 || zest > 1.0 { 1.0 } else { 0.92 } * self.temper.speed.clamp(0.3, 1.0);
        let ease = (self.clock * 3.0 * zest).min(1.0);
        let most = s.speed * hurry * zest * (1.0 - 0.3 * daze);
        let speed = ((gap.length() - ARRIVE * 0.75) * 2.4 * zest).clamp(0.35, most.max(0.35)) * ease;
        Wish { course: self.course().map(|c| wrap(c + unsure)), speed, zest, tied: None }
    }

    pub(super) fn swimming_pose(&self, s: &Swim) -> Pose {
        let b = &self.model.blueprint;
        let share = self.swimmer.sleek;
        let heading = Quat::from_rotation_z(self.sim.heading());
        let pitch = s.prone * share - self.swimmer.nose.at;
        let bank = self.swimmer.bank.at;
        let mut pose = Pose::rest(b);
        pose.rotation = heading * Quat::from_rotation_y(pitch) * Quat::from_rotation_x(-bank);
        pose.position = heading * (b.centre - b.mass.centre.with_z(0.0));
        pose.bend.y = self.look[0].at * 0.2;
        pose.head = heading
            * Quat::from_rotation_z(self.look[0].at * NOD)
            * Quat::from_rotation_x(-bank * 0.8)
            * Quat::from_rotation_y((self.look[1].at * NOD + pitch * 0.45).clamp(-0.5, 0.5));
        pose.feet = b.feet().map(|f| pose.position + pose.rotation * (f - b.centre));
        for (i, arm) in pose.arms.iter_mut().enumerate() {
            let round = (i as f32 + 0.5) * TAU / crate::swim::ARMS as f32;
            let trail = b.arms.get(i).map_or(0.0, Arm::splay) * (s.prone - DROOPS).max(0.0);
            *arm = vec2(-0.55, 0.05) * share * round.cos() - vec2(0.25, 0.12) * share;
            *arm -= vec2(4.8, 2.6) * trail * share;
        }
        pose
    }

    pub(super) fn tread_water(&self, s: &Swim, pose: &mut Pose, settled: f32) {
        let free = 1.0 - settled;
        self.swimmer.wave(s, pose, free * free.max(0.3));
        let up = BOBS * wave(self.age, 0.3) * free;
        pose.position.z += up;
        for (i, arm) in pose.arms.iter_mut().enumerate() {
            let turn = i as f32 * 0.375;
            arm.x += TREADS * wave(self.age + turn / 0.35, 0.35);
            arm.y += TREADS * 1.3 * wave(self.age + turn / 0.35 - 0.7, 0.35);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animals::Species;
    use crate::pet::{Input, Outline};
    use crate::raster::Canvas;
    use crate::wear::Accessory;

    fn swimmers() -> impl Iterator<Item = (Species, Swim)> {
        Species::ALL.into_iter().filter_map(|s| Some((s, s.swim()?)))
    }

    fn travel(s: Species, to: Vec2, fps: f32, mut see: impl FnMut(&Pet)) -> (Vec2, f32) {
        let mut pet = Pet::with_grain(s, 0, Accessory::None, 7, 0.06);
        let (mut at, mut came) = (Vec2::ZERO, 0.0);
        for i in 0..(9.0 * fps) as usize {
            at += pet.update(1.0 / fps, Input { pointer: Some(to - at), ..Input::default() });
            if pet.state == State::Travel {
                came = i as f32 / fps;
            }
            see(&pet);
        }
        (at, came)
    }

    #[test]
    fn it_swims_all_the_way_at_any_frame_rate() {
        for (s, _) in swimmers() {
            let to = vec2(-5.0, 2.5);
            let (at, came) = travel(s, to, 60.0, |_| {});
            assert!(at.distance(to) < 1.0, "{} stops at {at}", s.id());
            assert!((1.0..7.5).contains(&came), "{} takes {came} s", s.id());
            for fps in [30.0, 144.0] {
                let (other, then) = travel(s, to, fps, |_| {});
                assert!(at.distance(other) < 0.3, "{} {fps} {at} {other}", s.id());
                assert!((came - then).abs() < 0.35, "{} {fps} {came} {then}", s.id());
            }
        }
    }

    #[test]
    fn it_never_touches_the_ground_or_the_edge_of_the_picture_on_the_way() {
        let mut canvas = Canvas::default();
        for (s, _) in swimmers() {
            let mut n = 0;
            travel(s, vec2(-6.0, 5.0), 60.0, |p| {
                n += 1;
                if p.state != State::Travel || n % 4 != 0 {
                    return;
                }
                assert!(p.lowest(&p.after) > 0.02, "{} scrapes along", s.id());
                p.draw(&mut canvas, 32.0, Outline::Sticker, true);
                let (w, h) = (canvas.width, canvas.height);
                let edge = (0..w).flat_map(|x| [x, (h - 1) * w + x]);
                let edge = edge.chain((0..h).flat_map(|y| [y * w, y * w + w - 1]));
                assert!(edge.into_iter().all(|i| canvas.pixels[i] >> 24 == 0), "{} is cut off", s.id());
            });
        }
    }

    #[test]
    fn its_head_stays_on_its_shoulders_in_every_move() {
        for (s, _) in swimmers() {
            for m in s.habits().moves {
                let mut pet = Pet::with_grain(s, 0, Accessory::None, 7, 0.06);
                pet.begin(m.mood);
                for i in 0..200 {
                    pet.update(TICK, Input { pointer: Some(vec2(0.3, -0.3)), ..Input::default() });
                    let bent = pet.after.head.angle_between(pet.after.rotation);
                    assert!(bent < 1.45, "{} {} turns its head by {bent} at {i}", s.id(), m.label);
                }
            }
        }
    }
}
