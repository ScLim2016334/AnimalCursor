//! Follow the sampled cursor trail in logical screen points. The screen's +Y
//! axis points down, so yaw zero faces down and positive π/2 faces right.
//! Hosts supply monotonic seconds and the current monitor's usable rectangle.

use crate::animation::Pose;
use std::collections::VecDeque;
use std::f64::consts::{PI, TAU};

pub const SIDE: f64 = 128.0;
const GAP: f64 = 46.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    fn distance(self, other: Self) -> f64 {
        (self.x - other.x).hypot(self.y - other.y)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    fn bound(self, p: Point, margin: f64) -> Point {
        // The work area can shrink temporarily during a display change.
        let inset = margin.min(self.width / 2.0).min(self.height / 2.0);
        Point {
            x: p.x.max(self.x + inset).min(self.x + self.width - inset),
            y: p.y.max(self.y + inset).min(self.y + self.height - inset),
        }
    }
}

fn delta(angle: f64) -> f64 {
    angle.sin().atan2(angle.cos())
}

fn ease(rate: f64, dt: f64) -> f64 {
    1.0 - (-rate * dt).exp()
}

pub const PET_SIZES: [u16; 6] = [50, 75, 100, 125, 150, 200];

pub struct Motion {
    size_percent: u16,
    pub center: Point,
    pub pose: Pose,
    direction: f64,
    bearing: f64,
    // Foot follows the path exactly. Clearance displaces the displayed pet
    // near a stationary cursor without modifying its future trajectory.
    foot: Point,
    clearance: Point,
    trail: VecDeque<Point>,
    remaining: f64,
    speed: f64,
    mouse: Option<Point>,
    display: Option<Rect>,
    last_activity: f64,
    last_tap: f64,
    down: bool,
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            size_percent: 100,
            center: Point::default(),
            pose: Pose {
                heading: 0.52,
                ..Pose::default()
            },
            direction: 1.0,
            bearing: 0.52,
            foot: Point::default(),
            clearance: Point::default(),
            trail: VecDeque::new(),
            remaining: 0.0,
            speed: 0.0,
            mouse: None,
            display: None,
            last_activity: 0.0,
            last_tap: f64::NEG_INFINITY,
            down: false,
        }
    }
}

impl Motion {
    pub fn size_percent(&self) -> u16 {
        self.size_percent
    }

    pub fn set_size(&mut self, percent: u16) {
        self.size_percent = if PET_SIZES.contains(&percent) {
            percent
        } else {
            100
        };
    }

    fn scale(&self) -> f64 {
        f64::from(self.size_percent) / 100.
    }

    pub fn pixel_side(&self, dpi_scale: f64) -> i32 {
        (SIDE * self.scale() * dpi_scale).round() as i32
    }

    pub fn restart(&mut self) {
        *self = Self {
            size_percent: self.size_percent,
            ..Self::default()
        };
    }

    fn time_step(&mut self, now: f64) -> f64 {
        let dt = (now - self.pose.t).clamp(0.001, 0.08);
        self.pose.t = now;
        dt
    }

    fn reset_trail(&mut self) {
        self.foot = self.center;
        self.clearance = Point::default();
        self.trail.clear();
        self.remaining = 0.0;
        self.speed = 0.0;
    }

    fn advance(&mut self, target: Point, dt: f64) {
        let previous = self.trail.back().copied().unwrap_or(self.foot);
        let length = target.distance(previous);
        if length > 0.25 {
            self.remaining += length;
            self.trail.push_back(target);
        }
        // Spend the distance budget on consecutive segments, including each
        // corner of a sharp bend even when several samples fit into a tick.
        let excess = (self.remaining - GAP * self.scale()).max(0.0);
        self.speed += (excess * 12.0 - self.speed) * ease(33.0, dt);
        let mut budget = if excess < 0.2 {
            excess
        } else {
            excess.min(self.speed * dt)
        };
        if budget >= excess {
            self.speed = 0.0;
        }
        while budget > 0.0 {
            let Some(&next) = self.trail.front() else {
                break;
            };
            let length = next.distance(self.foot);
            let step = budget.min(length);
            if step >= length {
                self.foot = next;
                self.trail.pop_front();
            } else {
                self.foot.x += (next.x - self.foot.x) * step / length;
                self.foot.y += (next.y - self.foot.y) * step / length;
            }
            self.remaining -= step;
            budget -= step;
        }
    }

    /// Park at the current location, discarding all pending travel.
    pub fn settle(&mut self, now: f64) -> Pose {
        let dt = self.time_step(now);
        self.mouse = None;
        self.down = false;
        self.last_tap = f64::NEG_INFINITY;
        self.reset_trail();
        self.bearing = self.direction * 0.52;
        let p = &mut self.pose;
        p.tap = 0.0;
        p.run *= (-15.0 * dt).exp();
        p.gaze *= (-10.0 * dt).exp();
        p.look *= (-10.0 * dt).exp();
        p.heading += delta(self.bearing - p.heading) * ease(6.0, dt);
        p.sleep = true;
        p.rest += (1.0 - p.rest) * ease(4.0, dt);
        self.pose
    }

    /// A dropped pet starts its next path here, including on a new monitor.
    pub fn move_resting_pet(&mut self, proposed: Point, frame: Rect) {
        if self.pose.sleep {
            self.center = frame.bound(proposed, 44.0 * self.scale());
            self.foot = self.center;
            self.display = Some(frame);
        }
    }

    pub fn step(&mut self, now: f64, pointer: Point, pressed: bool, frame: Rect) -> Pose {
        let dt = self.time_step(now);
        let click = pressed && !self.down;
        if click {
            self.last_tap = now;
        }
        if self.mouse != Some(pointer) || click {
            self.last_activity = now;
        }
        self.mouse = Some(pointer);
        self.down = pressed;
        self.pose.tap = (1.0 - (now - self.last_tap) * 2.0).max(0.0);

        let scale = self.scale();
        let bound = |p| frame.bound(p, SIDE * scale / 2.0);
        let target = bound(pointer);
        if self.display != Some(frame) {
            self.display = Some(frame);
            self.direction = if target.x < frame.x + (SIDE / 2.0 + GAP) * scale {
                -1.0
            } else {
                1.0
            };
            self.center = bound(Point {
                x: target.x - self.direction * GAP * scale,
                y: target.y,
            });
            self.bearing = self.direction * 0.52;
            self.pose.heading = self.bearing;
            self.reset_trail();
            self.pose.run = 0.0;
            self.last_activity = now;
        }
        let previous = self.foot;
        self.advance(target, dt);
        let dx = self.foot.x - previous.x;
        let dy = self.foot.y - previous.y;
        let travel = dx.hypot(dy);
        if travel > 0.08 {
            self.bearing = dx.atan2(dy);
            if dx.abs() > 0.25 * travel {
                self.direction = dx.signum();
            }
        }

        let idle = now - self.last_activity;
        let separation = self.foot.distance(pointer);
        let mut offset = Point::default();
        if separation < 40.0 * scale && idle > 0.045 && travel / dt < 100.0 {
            let angle = if separation > 5.0 {
                (self.foot.y - pointer.y).atan2(self.foot.x - pointer.x)
            } else if self.direction > 0.0 {
                PI
            } else {
                0.0
            };
            let mut end = bound(Point {
                x: pointer.x + 43.0 * scale * angle.cos(),
                y: pointer.y + 43.0 * scale * angle.sin(),
            });
            if end.distance(pointer) < 38.0 * scale {
                let side = if pointer.x < frame.x + frame.width / 2.0 {
                    43.0
                } else {
                    -43.0
                };
                end = bound(Point {
                    x: pointer.x + side * scale,
                    y: pointer.y,
                });
            }
            offset = Point {
                x: end.x - self.foot.x,
                y: end.y - self.foot.y,
            };
        }
        let blend = ease(15.0, dt);
        self.clearance.x += (offset.x - self.clearance.x) * blend;
        self.clearance.y += (offset.y - self.clearance.y) * blend;
        self.center = bound(Point {
            x: self.foot.x + self.clearance.x,
            y: self.foot.y + self.clearance.y,
        });

        let p = &mut self.pose;
        let activity = (travel / dt / 170.0).min(1.0);
        p.run += (activity - p.run) * ease(if activity > p.run { 19.0 } else { 12.0 }, dt);
        p.phase += (23.0 * dt).min(travel * TAU / 58.0);
        let posing = idle > 0.72 && p.run < 0.04;
        let target_yaw = if posing {
            self.direction * 0.52
        } else {
            self.bearing
        };
        let turn = delta(target_yaw - p.heading) * ease(if posing { 4.5 } else { 17.0 }, dt);
        p.heading += turn.clamp(-15.0 * dt, 15.0 * dt);
        p.sleep = idle > 5.0;
        let rest_target = if p.sleep { 1.0 } else { 0.0 };
        p.rest += (rest_target - p.rest) * ease(if p.sleep { 3.8 } else { 13.0 }, dt);
        let toward_pointer = (pointer.x - self.center.x).atan2(pointer.y - self.center.y);
        let focus = (if posing { 0.34 } else { 1.0 }) * (1.0 - p.rest);
        let yaw = delta(toward_pointer - p.heading).clamp(-0.55, 0.55) * focus;
        p.gaze += (yaw - p.gaze) * blend;
        let pitch = ((pointer.y - self.center.y) / 95.0).clamp(-1.0, 1.0) * (1.0 - p.rest);
        p.look += (pitch - p.look) * blend;
        self.pose
    }
}

/// A shake is four alternating horizontal strokes. Count distance in points
/// rather than per-frame velocity to preserve gesture sensitivity across rates.
#[derive(Default)]
pub struct HorizontalShake {
    previous: Option<Point>,
    extreme: f64,
    direction: f64,
    reversals: u8,
    last_stroke: f64,
    horizontal: f64,
    vertical: f64,
    cooldown_until: f64,
}

impl HorizontalShake {
    fn begin(&mut self, point: Point, now: f64) {
        *self = Self {
            previous: Some(point),
            extreme: point.x,
            last_stroke: now,
            ..Self::default()
        };
    }

    pub fn sample(&mut self, point: Point, now: f64) -> bool {
        if now < self.cooldown_until {
            return false;
        }
        let Some(last) = self.previous.filter(|_| now - self.last_stroke <= 0.28) else {
            self.begin(point, now);
            return false;
        };
        self.previous = Some(point);
        self.horizontal += (point.x - last.x).abs();
        self.vertical += (point.y - last.y).abs();
        let dx = point.x - self.extreme;
        if self.direction * dx > 0.0 {
            self.extreme = point.x;
            return false;
        }
        if dx.abs() < 18.0 {
            return false;
        }
        if self.direction != 0.0 {
            self.reversals += 1;
        }
        self.direction = dx.signum();
        self.extreme = point.x;
        self.last_stroke = now;
        if self.reversals < 3 {
            return false;
        }
        let shake = self.horizontal > 2.25 * self.vertical;
        self.begin(point, now);
        if shake {
            self.cooldown_until = now + 2.2;
            self.previous = None;
        }
        shake
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 1200.0,
        height: 800.0,
    };
    const DT: f64 = 1.0 / 60.0;

    fn tick(m: &mut Motion, p: Point) -> Pose {
        m.step(m.pose.t + DT, p, false, SCREEN)
    }

    #[test]
    fn resizing_scales_clearance_and_keeps_the_resting_anchor() {
        let mut m = Motion::default();
        for percent in PET_SIZES {
            m.set_size(percent);
            m.restart();
            let scale = f64::from(percent) / 100.;
            let p = Point { x: 600., y: 400. };
            tick(&mut m, p);
            assert_eq!(m.center.x, p.x - GAP * scale);
            for dpi in [1., 1.25, 1.5, 2., 3.] {
                assert_eq!(m.pixel_side(dpi), (128. * dpi * scale).round() as i32);
            }
            m.settle(0.3);
            m.move_resting_pet(Point::default(), SCREEN);
            assert_eq!(m.center.x, 44. * scale);
            assert_eq!(m.center.y, 44. * scale);
            m.move_resting_pet(p, SCREEN);
            m.set_size(100);
            m.move_resting_pet(m.center, SCREEN);
            assert_eq!(m.center, p);
        }
        for invalid in [0, 1, 201, u16::MAX] {
            m.set_size(invalid);
            assert_eq!(m.size_percent(), 100);
        }
    }

    #[test]
    fn reversals_preserve_gap_and_screen_heading() {
        let mut m = Motion::default();
        let mut p = Point { x: 200.0, y: 300.0 };
        tick(&mut m, p);
        for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            for _ in 0..70 {
                p.x += 5.0 * dx;
                p.y += 5.0 * dy;
                tick(&mut m, p);
            }
            assert!((55.0..89.0).contains(&m.center.distance(p)));
            assert!((m.pose.heading.sin() - dx).abs() < 0.07);
            assert!((m.pose.heading.cos() - dy).abs() < 0.07);
            for _ in 0..30 {
                tick(&mut m, p);
            }
            let stop = Point {
                x: p.x - GAP * dx,
                y: p.y - GAP * dy,
            };
            assert!(m.center.distance(stop) < 0.65);
        }
    }

    #[test]
    fn corner_is_followed_without_cutting_and_hairpin_clears_pointer() {
        for hz in [30, 60, 120] {
            let mut m = Motion::default();
            for i in 0..=2 * hz {
                let t = i as f64 / hz as f64;
                let p = Point {
                    x: (200.0 + 600.0 * t).min(800.0),
                    y: (300.0 + 600.0 * (t - 1.0).max(0.0)).min(630.0),
                };
                m.step(t, p, false, SCREEN);
                assert!((m.center.x - 800.0).abs() < 0.01 || (m.center.y - 300.0).abs() < 0.01);
            }
            assert!(m.center.distance(Point { x: 800.0, y: 584.0 }) < 0.65);
            let mut p = Point { x: 800.0, y: 630.0 };
            for _ in 0..23 {
                p.y -= 1.0;
                tick(&mut m, p);
            }
            for _ in 0..90 {
                tick(&mut m, p);
            }
            assert!(m.center.distance(p) > 38.0);
        }
    }

    #[test]
    fn circle_turns_continuously_across_yaw_seam() {
        let mut m = Motion::default();
        let origin = Point { x: 600.0, y: 410.0 };
        for i in 0..3000 {
            let a = i as f64 / 38.0;
            let p = Point {
                x: origin.x + 200.0 * a.cos(),
                y: origin.y + 200.0 * a.sin(),
            };
            let before = m.pose.heading;
            let pose = tick(&mut m, p);
            assert!((pose.heading - before).abs() <= 15.0 * DT + 1e-8);
            if i > 90 {
                assert!((m.center.distance(origin) - 200.0).abs() < 0.1);
                assert!((52.0..93.0).contains(&m.center.distance(p)));
                assert!(m.trail.len() < 20);
            }
        }
    }

    #[test]
    fn sleep_click_park_drop_and_resume_on_another_monitor() {
        let mut m = Motion::default();
        let p = Point { x: 650.0, y: 380.0 };
        tick(&mut m, p);
        for _ in 0..420 {
            tick(&mut m, p);
        }
        assert!(m.pose.sleep && m.pose.rest > 0.99);
        let tap = m.step(m.pose.t + DT, p, true, SCREEN);
        assert!(!tap.sleep && tap.tap == 1.0);
        assert_eq!(m.step(m.pose.t + 0.6, p, true, SCREEN).tap, 0.0);
        tick(&mut m, Point { x: 200.0, y: 700.0 });
        let anchor = m.center;
        let left = Rect {
            x: -1100.0,
            y: -200.0,
            width: 1100.0,
            height: 720.0,
        };
        let far = Point {
            x: -2000.0,
            y: 1100.0,
        };
        m.move_resting_pet(far, left);
        assert_eq!(m.center, anchor);
        for _ in 0..150 {
            m.settle(m.pose.t + DT);
            assert_eq!(m.center, anchor);
        }
        assert!(m.pose.sleep && m.pose.rest > 0.99 && m.pose.run < 0.01);
        m.move_resting_pet(far, left);
        assert_eq!(
            m.center,
            Point {
                x: -1056.0,
                y: 476.0
            }
        );
        let drop = Point {
            x: -550.0,
            y: 160.0,
        };
        m.move_resting_pet(drop, left);
        m.settle(m.pose.t + DT);
        assert_eq!(m.center, drop);
        let next = Point {
            x: drop.x + 300.0,
            y: drop.y,
        };
        m.step(m.pose.t + DT, next, false, left);
        assert!(!m.pose.sleep && m.center.x > drop.x && m.center.x < drop.x + 100.0);
        assert_eq!(m.center.y, drop.y);
    }

    #[test]
    fn shake_excludes_circles_jitter_vertical_motion_and_slow_sweeps() {
        for hz in [30, 60, 120] {
            let hits = |seconds: i32, x: f64, y: f64, speed: f64| {
                let mut detector = HorizontalShake::default();
                (0..=seconds * hz)
                    .filter(|&i| {
                        let t = i as f64 / hz as f64;
                        let point = Point {
                            x: x * (t * speed).sin(),
                            y: y * (t * speed).cos(),
                        };
                        detector.sample(point, t)
                    })
                    .count()
            };
            for sign in [-1.0, 1.0] {
                assert_eq!(hits(2, sign * 72.0, 7.0, 24.0), 1);
                assert_eq!(hits(2, 72.0, sign * 72.0, 24.0), 0);
            }
            assert_eq!(hits(1, 6.0, 0.0, 24.0), 0);
            assert_eq!(hits(2, 0.0, 70.0, 24.0), 0);
            assert_eq!(hits(3, 70.0, 0.0, 5.0), 0);
            assert_eq!(hits(4, 50.0, 0.0, 24.0), 2);
        }
    }
}

impl Motion {
    pub fn guided(&mut self, now: f64, frame: Rect, g: crate::activity::Guide) -> Pose {
        self.pose.t = now;
        g.animate(&mut self.pose);
        self.center = Point { x: g.x, y: g.y };
        self.reset_trail();
        self.mouse = None;
        self.down = false;
        self.last_tap = f64::NEG_INFINITY;
        self.display = Some(frame);
        self.direction = if self.pose.heading.sin() < 0. {
            -1.
        } else {
            1.
        };
        self.bearing = self.pose.heading;
        self.last_activity = now;
        self.pose
    }
}
