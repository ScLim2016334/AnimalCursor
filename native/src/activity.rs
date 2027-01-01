//! A common, point-based controller for both desktop hosts. Y increases down.
//! Food is a world position. Changes to the cursor never steer an active chase.
use crate::animation::CLIPS;
use crate::motion::{Point, Rect};
pub const FOLLOW: i32 = 0;
pub const RETURN: i32 = 1;
pub const PLAY: i32 = 2;
pub const FEED: i32 = 3;
pub const FOOD: [&str; 15] = [
    "🍎", "🥕", "🦪", "🌽", "🥬", "🍓", "🍌", "🌻", "🐟", "🌸", "🍃", "🍣", "🦀", "🦗", "🥚",
];

#[derive(Default)]
pub struct Activity {
    mode: i32,
    last: Option<f64>,
    pace: f64,
    goal: Option<Point>,
    wait: f64,
    food: Option<(Point, f64)>,
    sample: Option<(Point, f64)>,
    eaten: Option<Point>,
    previous: usize,
    seed: u64,
    display: Option<Rect>,
    pet: usize,
}
#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct Guide {
    pub x: f64,
    pub y: f64,
    pub angle: f64,
    pub distance: f64,
    pub dt: f64,
    pub food_x: f64,
    pub food_y: f64,
    pub bite: f64,
    pub clip: i32,
    pub mode: i32,
    pub visible: bool,
}
fn distance(a: Point, b: Point) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}
fn bounded(r: Rect, p: Point, inset: f64) -> Point {
    let m = inset.min(r.width * 0.5).min(r.height * 0.5);
    Point {
        x: p.x.clamp(r.x + m, r.x + r.width - m),
        y: p.y.clamp(r.y + m, r.y + r.height - m),
    }
}
impl Activity {
    pub fn chasing(&self) -> bool {
        self.food.is_some()
    }
    pub fn reset(&mut self, mode: i32) {
        let seed = if self.seed != 0 {
            self.seed
        } else {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos() as u64
                | 1
        };
        *self = Self {
            mode,
            seed,
            ..Default::default()
        };
    }
    fn random(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 11) as f64 / ((1u64 << 53) as f64)
    }
    pub fn tick(
        &mut self,
        now: f64,
        pet: usize,
        center: Point,
        mouse: Point,
        r: Rect,
        scale: f64,
    ) -> Guide {
        // Freeze the food display for an entire chase, including across monitors.
        let r = if self.food.is_some() && pet == self.pet {
            self.display.unwrap_or(r)
        } else {
            r
        };
        if self.display != Some(r) || pet != self.pet {
            self.goal = None;
            self.food = None;
            self.sample = None;
            self.eaten = None;
            self.wait = 0.;
            self.display = Some(r);
            self.pet = pet;
        }
        let dt = self
            .last
            .replace(now)
            .map_or(1. / 60., |old| (now - old).clamp(0.001, 0.04));
        let mut g = Guide {
            x: center.x,
            y: center.y,
            dt,
            clip: -1,
            mode: self.mode,
            ..Default::default()
        };
        let margin = 64. * scale;

        let limit;
        match self.mode {
            RETURN => {
                // Pick a reachable approach point. A dragged pet can be closer to
                // the display edge than the normal trail allows.
                let target = bounded(r, mouse, margin);
                let d = distance(center, target);
                let ratio = if d > 0. {
                    (46. * scale / d).min(1.)
                } else {
                    0.
                };
                self.goal = Some(bounded(
                    r,
                    Point {
                        x: target.x + (center.x - target.x) * ratio,
                        y: target.y + (center.y - target.y) * ratio,
                    },
                    margin,
                ));
                // Walk most of the way, with a quicker stride on wide displays.
                limit = 210. + (distance(center, mouse) * 0.16).min(190.);
            }
            PLAY => {
                if now >= self.wait && self.goal.is_none() {
                    let x = if self.wait == 0. {
                        center.x
                    } else {
                        let a = self.random();
                        let d = (r.width * 0.42).min(510.) * (0.4 + 0.6 * a);
                        if center.x < r.x + r.width * 0.25
                            || (center.x < r.x + r.width * 0.75 && self.random() < 0.5)
                        {
                            center.x + d
                        } else {
                            center.x - d
                        }
                    };
                    self.goal = Some(Point {
                        x,
                        y: r.y + r.height,
                    });
                }
                self.goal = self.goal.map(|p| {
                    bounded(
                        r,
                        Point {
                            x: p.x,
                            y: r.y + r.height,
                        },
                        45. * scale,
                    )
                });
                limit = 128. * scale.sqrt();
            }
            FEED => {
                limit = 320. * scale.sqrt();
                if let Some((p, start)) = self.food {
                    let p = bounded(r, p, 19.);
                    let u = ((now - start) / 0.32).clamp(0., 1.);
                    let y =
                        p.y - 26. * (1. - u).powi(2) - 5. * (std::f64::consts::PI * u).sin().abs();
                    let icon = bounded(r, Point { x: p.x, y }, 18.);
                    g.food_x = icon.x;
                    g.food_y = icon.y;
                    g.visible = true;
                    let mouth = 17. * scale;
                    let ratio = (mouth / distance(center, p).max(mouth)).min(1.);
                    self.goal = Some(bounded(
                        r,
                        Point {
                            x: p.x + (center.x - p.x) * ratio,
                            y: p.y + (center.y - p.y) * ratio,
                        },
                        40. * scale,
                    ));
                    if self.wait > 0. {
                        self.goal = None;
                        g.bite = (1. - (self.wait - now) / 0.76).clamp(0., 1.);
                        if now >= self.wait {
                            self.food = None;
                            self.wait = 0.;
                            self.eaten = Some(mouse);
                            self.sample = None;
                            g.visible = false;
                        }
                    }
                } else if self.eaten.is_none_or(|p| distance(p, mouse) > 48.) {
                    match self.sample {
                        Some((p, start)) if distance(p, mouse) < 7. => {
                            if now - start >= 0.3 {
                                self.food = Some((bounded(r, mouse, 19.), now));
                                self.sample = None;
                            }
                        }
                        _ => self.sample = Some((mouse, now)),
                    }
                } else {
                    self.sample = None;
                }
            }
            _ => return g,
        }
        if let Some(goal) = self.goal {
            let len = distance(center, goal);
            let left = len;
            let desired = limit.min((2. * 1100. * left).sqrt());
            self.pace += (desired - self.pace) * (1. - (-10. * dt).exp());
            g.distance = left.min(self.pace * dt);
            g.angle = (goal.x - center.x).atan2(goal.y - center.y);
            if len > 0. {
                g.x += (goal.x - center.x) * g.distance / len;
                g.y += (goal.y - center.y) * g.distance / len;
            }
            if left - g.distance < 0.3 {
                self.pace = 0.;
                match self.mode {
                    RETURN => {
                        self.mode = FOLLOW;
                        g.mode = FOLLOW;
                    }
                    PLAY => {
                        const CHOICES: [&str; 13] = [
                            "hop",
                            "wave",
                            "wiggle",
                            "sit",
                            "sniff",
                            "lookAround",
                            "shy",
                            "roll",
                            "spin",
                            "stretch",
                            "yawn",
                            "pounce",
                            "shake",
                        ];
                        self.previous = (self.previous
                            + 1
                            + (self.random() * (CHOICES.len() - 1) as f64) as usize)
                            % CHOICES.len();
                        let i = CLIPS
                            .iter()
                            .position(|c| c.0 == CHOICES[self.previous])
                            .unwrap();
                        g.clip = i as i32;
                        self.goal = None;
                        self.wait = now + CLIPS[i].2 + 0.8 + self.random() * 3.2;
                    }
                    FEED => {
                        if self.food.is_some_and(|(_, start)| now - start >= 0.32) {
                            self.wait = now + 0.76;
                            g.clip = CLIPS.iter().position(|c| c.0 == "sniff").unwrap() as i32;
                        }
                    }
                    _ => {}
                }
            }
        } else {
            self.pace = 0.;
        }
        g
    }
}
impl Guide {
    pub fn animate(&self, p: &mut crate::animation::Pose) {
        let dt = self.dt;
        let rate = |x: f64| 1. - (-x * dt).exp();
        let speed = self.distance / dt;
        let gait = if self.mode == FEED { 1. } else { 0.52 };
        p.run += ((speed / 225.).min(gait) - p.run) * rate(16.);
        p.phase += (self.distance * std::f64::consts::TAU / 62.).min(if self.mode == FEED {
            21. * dt
        } else {
            10. * dt
        });
        let yaw = if speed > 1. {
            self.angle
        } else {
            0.46 * p.heading.sin().signum()
        };
        let offset = yaw - p.heading;
        p.heading += (offset.sin().atan2(offset.cos()) * rate(14.)).clamp(-14. * dt, 14. * dt);
        p.sleep = false;
        p.rest *= 1. - rate(12.);
        p.tap = 0.;
        p.gaze *= 1. - rate(12.);
        p.look += ((if self.bite > 0. { 0.85 } else { 0. }) - p.look) * rate(12.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::{Motion, PET_SIZES};
    const AREA: Rect = Rect {
        x: 0.,
        y: 0.,
        width: 1440.,
        height: 900.,
    };
    const MOUSE: Point = Point { x: 1100., y: 350. };
    fn at(g: Guide) -> Point {
        Point { x: g.x, y: g.y }
    }
    #[test]
    fn rest_rejoins_without_a_jump_or_stale_path() {
        for percent in PET_SIZES {
            for target in [MOUSE, Point { x: 0., y: 0. }, Point { x: 1440., y: 899. }] {
                let mut motion = Motion::default();
                motion.set_size(percent);
                motion.step(0., MOUSE, false, AREA);
                motion.settle(2.);
                motion.move_resting_pet(Point { x: 0., y: 0. }, AREA);
                let mut activity = Activity::default();
                activity.reset(RETURN);
                let mut done = false;
                for i in 0..900 {
                    let t = 66. + i as f64 / 60.;
                    let old = motion.center;
                    let g = activity.tick(t, 6, old, target, AREA, percent as f64 / 100.);
                    let p = motion.guided(t, AREA, g);
                    assert!(distance(old, motion.center) <= 7. && !p.sleep && p.run <= 0.53);
                    if g.mode == FOLLOW {
                        let last = motion.center;
                        motion.step(t + 1. / 60., target, false, AREA);
                        assert!(distance(last, motion.center) < 1.);
                        done = true;
                        break;
                    }
                }
                assert!(done);
            }
        }
    }
    #[test]
    fn bottom_play_has_variety_and_ignores_the_pointer() {
        let mut a = Activity {
            seed: 100,
            ..Default::default()
        };
        a.reset(PLAY);
        let mut c = MOUSE;
        let mut seen = std::collections::HashSet::new();
        let mut previous = -1;
        for i in 0..5400 {
            let g = a.tick(i as f64 / 60., 0, c, Point { x: i as f64, y: 0. }, AREA, 1.);
            assert!(distance(c, at(g)) < 3.);
            c = at(g);
            if g.clip >= 0 {
                assert_ne!(previous, g.clip);
                previous = g.clip;
                seen.insert(g.clip);
            }
            if previous >= 0 {
                assert!((c.y - 855.).abs() < 0.4 && c.x >= 45. && c.x <= 1395.);
            }
        }
        assert!(seen.len() >= 5);
    }
    #[test]
    fn dwell_drop_chase_eat_and_rearm() {
        let mut a = Activity::default();
        a.reset(FEED);
        let mut c = Point { x: 250., y: 350. };
        let other = Point { x: -500., y: 200. };
        let mut bites = 0;
        for i in 0..420 {
            let mouse = if i < 30 { MOUSE } else { other };
            let r = if i < 30 {
                AREA
            } else {
                Rect { x: -1440., ..AREA }
            };
            let g = a.tick(i as f64 / 60., 6, c, mouse, r, 1.);
            if i < 18 {
                assert!(!g.visible && g.distance == 0.);
            }
            if i == 120 {
                assert!(g.visible && g.food_x == MOUSE.x && g.x > 700.);
            }
            if g.clip >= 0 {
                assert_eq!(CLIPS[g.clip as usize].0, "sniff");
                assert!(distance(at(g), MOUSE) < 18.);
                bites += 1;
            }
            c = at(g);
            if bites == 1 && !g.visible {
                break;
            }
        }
        assert_eq!(bites, 1);
        assert!(!a.chasing());
        for i in 0..60 {
            let g = a.tick(
                10. + i as f64 / 60.,
                6,
                c,
                other,
                Rect { x: -1440., ..AREA },
                1.,
            );
            if i == 59 {
                assert!(g.visible);
            }
        }
        a.reset(PLAY);
        assert!(!a.chasing());
    }
    #[test]
    fn waiting_for_a_treat_does_not_follow_or_repeat() {
        let mut a = Activity::default();
        a.reset(FEED);
        let mut c = MOUSE;
        let mut bites = 0;
        for i in 0..500 {
            let mouse = if i < 100 {
                Point {
                    x: i as f64 * 10.,
                    y: 400.,
                }
            } else {
                MOUSE
            };
            let g = a.tick(i as f64 / 60., 2, c, mouse, AREA, 1.);
            if i < 100 {
                assert!(!g.visible && g.distance == 0.);
            }
            bites += usize::from(g.clip >= 0);
            c = at(g);
        }
        assert_eq!(bites, 1);
    }
    #[test]
    fn calls_and_food_cover_the_roster() {
        use std::collections::HashSet;
        assert_eq!(
            FOOD.iter().collect::<HashSet<_>>().len(),
            crate::animation::PETS.len()
        );
        let mut sounds = HashSet::new();
        for pet in 0..FOOD.len() {
            for up in [false, true] {
                let bytes = crate::calls::call(pet, up);
                assert_eq!(&bytes[..4], b"RIFF");
                assert_eq!(
                    u32::from_le_bytes(bytes[40..44].try_into().unwrap()) as usize,
                    bytes.len() - 44
                );
                let peak = bytes[44..]
                    .chunks_exact(2)
                    .map(|s| i16::from_le_bytes([s[0], s[1]]).unsigned_abs())
                    .max()
                    .unwrap();
                assert!((3000..=12700).contains(&peak));
                assert!(sounds.insert(bytes));
            }
        }
    }
}
