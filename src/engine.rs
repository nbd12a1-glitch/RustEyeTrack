use crate::Pose;
use std::time::Duration;

/// Monotonic timestamp; head is already converted to OpenTrack axes.
/// Gaze is a calibrated horizontal offset in degrees, None if eyes are invalid.
#[derive(Debug, Clone, Copy)]
pub struct Sample {
    pub at: Duration,
    pub head: Pose,
    pub gaze_yaw: Option<f64>,
}
const HOLD: Duration = Duration::from_millis(150);
const FADE: Duration = Duration::from_millis(350);

#[derive(Default)]
pub struct Engine {
    reference: Option<Pose>,
    last: Option<Sample>,
    last_at: Option<Duration>,
    paused: bool,
    gaze_enabled: bool,
}
impl Engine {
    pub fn ingest(&mut self, mut sample: Sample) {
        if self.paused || self.last_at.is_some_and(|t| sample.at <= t) { return; }
        if !self.gaze_enabled || sample.gaze_yaw.is_some_and(|v| !v.is_finite()) {
            sample.gaze_yaw = None;
        }
        self.reference.get_or_insert(sample.head);
        self.last_at = Some(sample.at);
        self.last = Some(sample);
    }
    pub fn recenter(&mut self) {
        self.reference = self.last.map(|s| s.head);
        if let Some(s) = &mut self.last { s.gaze_yaw = None; }
    }
    pub fn set_gaze_enabled(&mut self, enabled: bool) {
        self.gaze_enabled = enabled;
        if !enabled { if let Some(s) = &mut self.last { s.gaze_yaw = None; } }
    }
    pub fn set_paused(&mut self, paused: bool) {
        if self.paused != paused {
            self.paused = paused;
            self.last = None;
            self.reference = None;
        }
    }
    pub fn output(&self, now: Duration) -> Pose {
        let (Some(s), Some(r)) = (self.last, self.reference) else {return Pose::ZERO};
        if self.paused || now < s.at { return Pose::ZERO; }
        let age = now - s.at;
        if age >= HOLD + FADE { return Pose::ZERO; }
        let weight = 1. - age.saturating_sub(HOLD).as_secs_f64() / FADE.as_secs_f64();
        let mut out = s.head.values();
        let center = r.values();
        for (i, v) in out.iter_mut().enumerate() {
            *v = if i < 3 { (*v-center[i]).clamp(-100.,100.) }
                 else { ((*v % 360. - center[i] % 360. + 180.).rem_euclid(360.))-180. };
        }
        out[3] = (out[3]*2.5 + s.gaze_yaw.unwrap_or(0.).clamp(-20.,20.)*0.5).clamp(-180.,180.);
        out[4] = (out[4]*1.5).clamp(-90.,90.);
        for v in &mut out { *v *= weight; }
        Pose::new(out).unwrap_or(Pose::ZERO)
    }
}
