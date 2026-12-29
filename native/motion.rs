//! Android accelerometer processing. All coordinates are screen-relative and
//! measured in m/s²; time is the sensor's monotonic nanosecond timestamp.
//! This file is deliberately independent of JNI and the renderer so recorded
//! sensor gestures can be tested without a phone or Android SDK.
const G: f32 = 9.80665;
const MIN_PULSE_NS: i64 = 155_000_000;
const MAX_PULSE_NS: i64 = 850_000_000;
const BURST_NS: i64 = 2_500_000_000;
const GAP_NS: i64 = 500_000_000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reaction {
    pub level: i32,
    pub direction: [f32; 2],
}

#[derive(Default)]
pub struct Motion {
    last: Option<i64>,
    prior: [f32; 3],
    gravity: [f32; 3],
    last_pulse: Option<i64>,
    last_reaction: Option<i64>,
    burst_start: i64,
    pulses: u8,
    emitted: i32,
    pulse_dir: [f32; 3],
    armed: bool,
    target: [f32; 2],
    velocity: [f32; 2],
    age: f32,
    pending: Option<Reaction>,
    active_for: f32,
}

fn len(v: [f32; 3]) -> f32 { v.into_iter().map(|x| x*x).sum::<f32>().sqrt() }
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 { a.into_iter().zip(b).map(|(x,y)|x*y).sum() }
fn delta(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn normalize(v: [f32; 3]) -> [f32; 3] { let r=len(v).max(1e-6); v.map(|x|x/r) }

impl Motion {
    pub fn reset(&mut self) { *self=Self::default(); }

    pub fn sample(&mut self, a: [f32; 3], ns: i64, sensitivity: f32, shake: bool,
                  gravity: bool, cooldown: f32) -> i32 {
        if ns <= 0 || a.iter().any(|x| !x.is_finite() || x.abs() > 200.0) { return 0; }
        if self.last.is_some_and(|last| ns <= last) { return 0; }
        let old = self.last.replace(ns);
        let dt = old.map_or(0.0, |t| (ns-t) as f32*1e-9);
        self.age=0.0;
        // Lifecycle resets, long gaps and device rotation must not look like shakes.
        if old.is_none() || ns-old.unwrap_or(ns)>GAP_NS {
            self.gravity=a;
            self.prior=a;
            self.last_pulse=None;
            self.emitted=0;
            self.pulses=0;
            self.armed=true;
            self.update_target(gravity);
            return 0;
        }
        let sensitivity=if sensitivity.is_finite() { sensitivity.clamp(0.5,2.0) } else { 1.0 };
        let cooldown=if cooldown.is_finite() { cooldown.clamp(0.0,15.0) } else { 2.0 };
        let linear=delta(a,self.gravity);
        let force=len(linear);
        let jerk=len(delta(a,self.prior))/dt.max(0.008);
        self.prior=a;
        let gravity_like=(len(a)-G).abs()<1.5;
        // Track deliberate slow tilt, not a quick high-energy acceleration peak.
        let tau=if gravity_like && jerk<35.0 { 0.21 } else { 1.2 };
        let alpha=1.0-(-dt/tau).exp();
        for (g,x) in self.gravity.iter_mut().zip(a) { *g+=(x-*g)*alpha; }
        self.update_target(gravity);
        if !shake {
            self.last_pulse=None; self.pulses=0; self.emitted=0; self.armed=true;
            self.pending=None;
            return 0;
        }
        let gentle=3.9/sensitivity;
        let strong=11.4/sensitivity;
        if force<gentle*0.54 { self.armed=true; }
        if force<gentle { return 0; }
        let direction=normalize(linear);
        // An alternating acceleration may cross zero between samples. A reversal
        // counts as another peak; a sustained acceleration does not.
        let reversed=dot(direction,self.pulse_dir) < -0.35;
        // If the same oscillation becomes strong before it falls below the
        // hysteresis threshold, upgrade its reaction rather than count a pulse.
        let upgrade=self.emitted>0 && self.emitted<3 && force>=strong
            && self.last_pulse.is_some_and(|t| ns-t<MIN_PULSE_NS);
        if !upgrade && (!(self.armed || reversed)
            || self.last_pulse.is_some_and(|t|ns-t<MIN_PULSE_NS)
            || (gravity_like && jerk<35.0)) { return 0; }
        if !upgrade {
            let new_burst=self.last_pulse.is_none_or(|t|ns-t>MAX_PULSE_NS)
                || ns-self.burst_start>BURST_NS;
            if new_burst { self.burst_start=ns; self.pulses=0; self.emitted=0; }
            self.pulses=self.pulses.saturating_add(1);
            self.last_pulse=Some(ns);
            self.armed=false;
            self.pulse_dir=direction;
        }
        let level=if self.pulses>=4 { 4 } else if force>=strong { 3 }
            else if self.pulses>=2 { 2 } else { 1 };
        // The cooldown gates each distinct gesture. A stronger reaction can
        // still supersede a weaker one within that same accepted gesture.
        if level<=self.emitted || (self.emitted==0 && self.last_reaction.is_some_and(|t|
            (ns-t) as f32*1e-9 < cooldown)) { return 0; }
        self.emitted=level;
        self.last_reaction=Some(ns);
        let r=Reaction{level,direction:[-direction[0],-direction[1]]};
        self.pending=Some(r);
        level
    }

    fn update_target(&mut self, enabled: bool) {
        // Accelerometer reports support acceleration, opposite the downhill
        // direction. Use only its screen-plane projection with a dead zone.
        let x=-self.gravity[0]/G;
        let y=-self.gravity[1]/G;
        let norm=x.hypot(y);
        let strength=((norm-0.15)/0.85).clamp(0.0,1.0);
        self.target=if enabled && norm>0.15 { [x/norm*strength*1.1,y/norm*strength*1.1] } else { [0.0;2] };
        if !enabled { self.velocity=[0.;2]; }
    }

    pub fn take_reaction(&mut self) -> Option<Reaction> {
        let r=self.pending.take()?;
        self.active_for=match r.level { 1=>1.1, 2=>1.6, 3=>3.0, _=>4.0 };
        Some(r)
    }

    pub fn reacting(&self)->bool { self.active_for>0.0 }

    pub fn advance(&mut self, seconds: f32) -> [f32;2] {
        let dt=if seconds.is_finite() { seconds.clamp(0.,0.25) } else { 0.0 };
        self.age+=dt;
        self.active_for=(self.active_for-dt).max(0.0);
        if self.age>0.45 { self.target=[0.;2]; }
        let a=1.0-(-dt*12.0).exp();
        for (v,target) in self.velocity.iter_mut().zip(self.target) { *v+=(target-*v)*a; }
        self.velocity
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(m: &mut Motion, t:i64, x:f32, y:f32, z:f32) -> i32 {
        m.sample([x,y,z],t,1.,true,true,2.)
    }
    #[test]
    fn gestures_escalate_and_cooldown_gates_new_gestures() {
        let mut m=Motion::default(); let start=1_000_000_000;
        assert_eq!(sample(&mut m,start,0.,0.,G),0);
        assert_eq!(sample(&mut m,start+20_000_000,5.5,0.,G),1);
        assert_eq!(sample(&mut m,start+40_000_000,0.,0.,G),0);
        assert_eq!(sample(&mut m,start+210_000_000,-6.,0.,G),2);
        assert_eq!(sample(&mut m,start+400_000_000,13.,0.,G),3);
        assert_eq!(sample(&mut m,start+600_000_000,-15.,0.,G),4);
        assert_eq!(m.take_reaction().unwrap().level,4);
        assert_eq!(sample(&mut m,start+1_000_000_000,0.,0.,G),0);
        assert_eq!(sample(&mut m,start+1_500_000_000,0.,0.,G),0);
        assert_eq!(sample(&mut m,start+1_650_000_000,6.,0.,G),0);
    }
    #[test]
    fn slow_tilt_never_shakes_and_points_downhill() {
        let mut m=Motion::default();
        for i in 0..=180 {
            let theta=(i as f32/120.).min(1.)*0.9;
            assert_eq!(sample(&mut m,1_000_000_000+i*20_000_000,-G*theta.sin(),0.,G*theta.cos()),0);
            m.advance(0.02);
        }
        let v=m.advance(0.02); assert!(v[0]>0.6 && v[1].abs()<0.01,"{v:?}");
        for _ in 0..100 { m.advance(0.02); }
        assert!(m.advance(0.02)[0].abs()<0.01);
        m.reset(); assert_eq!(m.advance(0.02),[0.;2]);
    }
    #[test]
    fn disabling_or_bad_samples_do_not_trigger_reactions() {
        let mut m=Motion::default();
        assert_eq!(sample(&mut m,1,0.,0.,G),0);
        assert_eq!(sample(&mut m,1,f32::NAN,0.,G),0);
        assert_eq!(sample(&mut m,0,30.,0.,G),0);
        assert_eq!(m.sample([20.,0.,G],20_000_000,1.,false,false,2.),0);
        assert_eq!(m.take_reaction(),None);
        assert_eq!(m.advance(0.02),[0.;2]);
    }
}
