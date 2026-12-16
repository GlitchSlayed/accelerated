//! Selective ally cutaway in Freight. All seats, modules and nearby rolling
//! parts of an intervening friendly share one fade. Do not move the camera,
//! move the reticle, mute an opponent, or modify replicated visibility.
use accelerated::sim::{ATHLETES, Match, Mode, team};
use bevy::{camera::visibility::VisibilityRange, prelude::*};

pub fn range(level: u8) -> VisibilityRange {
    // Each grade clips the same screen-door samples over the entire frame.
    // Using a few shared thresholds also bounds the renderer's range table.
    VisibilityRange {
        start_margin: 0.0..[0.04, 5.7, 8.8, 13.2, 20.4][level as usize],
        end_margin: 4096.0..4096.0,
        use_aabb: false,
    }
}
pub fn rider() -> VisibilityRange {
    VisibilityRange {
        start_margin: 0.53..0.96,
        end_margin: 4096.0..4096.0,
        use_aabb: true,
    }
}
#[derive(Default)]
pub struct Cutaway(Vec<f32>);
impl Cutaway {
    pub fn sample(
        &mut self,
        g: &Match,
        local: usize,
        eye: Vec3,
        focus: Vec3,
        step: f32,
        playing: bool,
    ) -> [u8; ATHLETES] {
        let mut out = [0; ATHLETES];
        if !playing
            || g.mode != Mode::Convoy
            || !g.active(local)
            || eye.distance_squared(focus) < 0.36
        {
            self.0.clear();
            return out;
        }
        let anchor = g.runners[local].ride.driver.unwrap_or(local);
        let axis = eye - focus;
        let path = axis.length();
        let d = axis / path;
        self.0.resize(g.count(), 0.);
        for (i, blend) in self.0.iter_mut().enumerate() {
            let r = g.runners[i];
            if i == local
                || i == anchor
                || team(i) != team(local)
                || !g.active(i)
                || r.ride.driver.is_some()
            {
                *blend = 0.;
                continue;
            }
            let pos = r.p + Vec3::Y * 0.753;
            let along = (pos - focus).dot(d);
            if along <= 0.16 || along > path + 0.75 {
                *blend = 0.;
                continue;
            }
            let point = focus + d * along.clamp(0., path);
            let dist = (pos - point) * Vec3::new(1., 1.25, 1.);
            let t = ((1.98 - dist.length()) / 1.04).clamp(0., 1.);
            let target = t * t * (3. - 2. * t);
            let rate = if target > *blend { 33. } else { 14. };
            *blend += (target - *blend) * (1. - (-step.clamp(0., 0.08) * rate).exp());
            out[i] = (*blend * 4.).round() as u8;
        }
        for (i, r) in g.runners.iter().enumerate().take(g.count()) {
            if let Some(j) = r.ride.driver
                && j < g.count()
                && team(i) == team(local)
                && i != local
                && j != anchor
            {
                out[i] = out[j];
            }
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn friendly_between_the_camera_and_driver_is_dithered_without_moving_aim() {
        let mut g = Match::new(Mode::Convoy);
        g.runners[0].p = Vec3::ZERO;
        g.runners[2].p = Vec3::Z * 2.;
        g.runners[1].p = Vec3::Z * 2.1;
        g.runners[4].ride.driver = Some(2);
        let mut cut = Cutaway::default();
        let run = |cut: &mut Cutaway, g: &Match| {
            cut.sample(g, 0, Vec3::new(0., 2.7, 5.29), Vec3::Y * 0.79, 0.08, true)
        };
        let levels = run(&mut cut, &g);
        assert_eq!(levels[0], 0);
        assert_eq!(levels[1], 0);
        assert!(levels[2] >= 3);
        assert_eq!(levels[2], levels[4]);
        g.runners[0].ride.driver = Some(2);
        assert_eq!(run(&mut cut, &g)[2], 0);
        g.runners[0].ride.driver = None;
        g.runners[2].p = -Vec3::Z * 2.;
        assert_eq!(run(&mut cut, &g)[2], 0);
        g.runners[2].p = Vec3::new(4., 0., 2.);
        assert_eq!(run(&mut cut, &g)[2], 0);
        g.runners[2].p = Vec3::new(0., 4., 2.);
        assert_eq!(run(&mut cut, &g)[2], 0);
    }
    #[test]
    fn crowded_formation_has_a_real_rear_obstruction() {
        let mut g = Match::new(Mode::Convoy);
        g.runners[0].ride.frame = 1;
        g.runners[0].rig = g.runners[0].ride.spec().rig;
        for _ in 0..110 {
            g.tick_play(None);
        }
        let r = g.runners[0];
        let pivot = r.p + Vec3::Y * 1.16;
        let yaw = (-r.aim.x).atan2(-r.aim.z);
        let pitch = r.aim.y.asin() - 0.065;
        let eye = pivot
            + Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.) * Vec3::Z * 5.28
            + Vec3::Y * 1.41;
        let focus = r.p + Vec3::Y * 0.8;
        let mut cut = Cutaway::default();
        let levels = cut.sample(&g, 0, eye, focus, 0.08, true);
        assert_eq!(&levels[..6], &[0, 0, 0, 0, 4, 0]);
        // Leaving the camera path must not leave an invisible team mate.
        g.runners[4].p.x += 5.;
        let mut previous = 4;
        for _ in 0..15 {
            let fade = cut.sample(&g, 0, eye, focus, 1. / 60., true)[4];
            assert!(fade <= previous);
            previous = fade;
        }
        assert_eq!(previous, 0);
        assert_eq!(cut.sample(&g, 0, eye, focus, 0.08, false), [0; ATHLETES]);
    }
}
