//! Shared desktop animation timeline. Keep clip identifiers stable for the inspectors.
use std::f64::consts::{PI, TAU};
pub const PETS: &[(&str, &str)] = &[
    ("redpanda", "Red panda"),
    ("bunny", "Bunny"),
    ("otter", "Otter"),
    ("duck", "Duck"),
    ("capybara", "Capybara"),
    ("fox", "Fox"),
    ("monkey", "Monkey"),
    ("cockatiel", "Cockatiel"),
    ("penguin", "Penguin"),
    ("bee", "Honeybee"),
    ("ladybug", "Ladybug"),
    ("orca", "Orca"),
    ("octopus", "Octopus"),
    ("greensnake", "Green snake"),
    ("cobra", "Cobra"),
];
pub const CLIPS: &[(&str, &str, f64)] = &[
    ("idle", "Idle", 2.4),
    ("walk", "Walk", 1.05),
    ("run", "Run", 0.52),
    ("spin", "Spin", 1.05),
    ("roll", "Roll", 1.15),
    ("hop", "Hop", 0.82),
    ("pounce", "Pounce", 1.2),
    ("wave", "Wave", 1.65),
    ("swat", "Swat", 0.52),
    ("doubleSwat", "Double swat", 0.76),
    ("stretch", "Stretch", 1.8),
    ("sit", "Sit", 2.2),
    ("nap", "Nap", 3.0),
    ("wake", "Wake", 1.35),
    ("sniff", "Sniff", 1.45),
    ("lookAround", "Look around", 2.35),
    ("shy", "Shy", 1.7),
    ("wiggle", "Wiggle", 1.4),
    ("dizzy", "Dizzy", 1.9),
    ("shake", "Shake", 1.05),
    ("yawn", "Yawn", 1.95),
];

#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub t: f64,
    pub phase: f64,
    pub run: f64,
    pub heading: f64,
    pub rest: f64,
    pub look: f64,
    pub gaze: f64,
    pub tap: f64,
    pub turn: f64,
    pub bank: f64,
    pub lean: f64,
    pub sit: f64,
    pub cover: f64,
    pub wave: f64,
    pub fan: f64,
    pub crouch: f64,
    pub bow: f64,
    pub lift: f64,
    pub reach: f64,
    pub curl: f64,
    pub yawn: f64,
    pub sway: f64,
    pub leap: f64,
    pub wag: f64,
    pub strike: f64,
    pub other: f64,
    pub peek: f64,
    pub nod: f64,
    pub tilt: f64,
    pub ears: f64,
    pub squint: f64,
    pub dizzy: f64,
    pub sleep: bool,
}

pub fn smooth(x: f64) -> f64 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
fn pose(mut s: Pose, name: &str, u: f64) -> Pose {
    let beat = (PI * u).sin().powi(2);
    let cycle = TAU * u;
    let hold = smooth(u * 5.) * smooth((1. - u) * 5.);
    let peak = |centre: f64, width: f64| smooth(1. - (u - centre).abs() / width);
    let (sin, cos) = (f64::sin, f64::cos);
    match name {
        "spin" => {
            s.turn = TAU * smooth((u - 0.09) / 0.82);
            s.leap = 6.0 * beat;
            s.lean = 0.22 * sin(cycle) * hold;
            s.lift = beat;
            s.wag = 0.4 * sin(cycle);
        }
        "roll" => {
            s.bank = -TAU * smooth((u - 0.1) / 0.8);
            s.curl = hold;
            s.leap = 8.0 * beat;
            s.squint = hold;
        }
        "hop" => {
            s.leap = 14.0 * peak(0.5, 0.32) - 4.0 * (peak(0.15, 0.14) + peak(0.85, 0.14));
            s.lift = beat;
            s.nod = -0.25 * sin(cycle) * hold;
            s.ears = 0.34 * beat;
        }
        "pounce" => {
            s.crouch = peak(0.24, 0.23) + 0.72 * peak(0.8, 0.18);
            s.leap = 10.0 * peak(0.56, 0.26);
            s.reach = peak(0.65, 0.32);
            s.wag = 0.5 * sin(4.0 * cycle) * peak(0.23, 0.23);
            s.nod = -0.28 * peak(0.52, 0.2);
        }
        "wave" => {
            s.sit = hold;
            s.wave = hold;
            s.fan = hold * sin(3.0 * cycle);
            s.tilt = -0.18 * hold;
        }
        "swat" => {
            s.strike = peak(0.38, 0.37);
            s.lean = 0.15 * beat;
        }
        "doubleSwat" => {
            s.strike = peak(0.28, 0.27);
            s.other = peak(0.7, 0.27);
            s.lean = 0.19 * sin(cycle) * hold;
        }
        "stretch" => {
            s.bow = beat;
            s.reach = beat;
            s.squint = beat;
            s.ears = 0.26 * beat;
        }
        "sit" => {
            s.sit = hold;
            s.tilt = 0.15 * sin(cycle) * hold;
        }
        "nap" => {
            s.rest = 1.0;
            s.sleep = true;
        }
        "wake" => {
            s.bow = 0.8 * peak(0.38, 0.36);
            s.reach = peak(0.4, 0.38);
            s.squint = peak(0.21, 0.23);
            s.nod = -0.26 * peak(0.76, 0.23);
            s.ears = 0.27 * sin(cycle * 3.0) * beat;
        }
        "sniff" => {
            s.nod = hold * (0.42 + 0.13 * sin(4.0 * cycle));
            s.crouch = 0.58 * hold;
            s.peek = 0.39 * sin(cycle) * hold;
            s.ears = 0.15 * sin(cycle * 4.0) * hold;
        }
        "lookAround" => {
            s.peek = 0.93 * sin(cycle) * hold;
            s.tilt = 0.21 * cos(2.0 * cycle) * hold;
            s.nod = -0.13 * beat;
        }
        "shy" => {
            s.cover = hold;
            s.crouch = 0.5 * hold;
            s.squint = hold;
            s.ears = 0.42 * hold;
        }
        "wiggle" => {
            s.sway = sin(3.0 * cycle) * hold;
            s.wag = 0.61 * s.sway;
            s.lean = 0.22 * s.sway;
            s.crouch = 0.42 * hold;
        }
        "dizzy" => {
            s.tilt = 0.52 * cos(2.0 * cycle) * hold;
            s.lean = 0.24 * sin(2.0 * cycle) * hold;
            s.peek = 0.54 * sin(2.0 * cycle) * hold;
            s.dizzy = hold;
            s.squint = hold;
        }
        "shake" => {
            s.peek = 0.62 * sin(5.0 * cycle) * hold;
            s.lean = 0.17 * sin(5.0 * cycle - 1.0) * hold;
            s.ears = 0.31 * sin(5.0 * cycle - 0.7) * hold;
            s.wag = 0.48 * sin(5.0 * cycle - 2.0) * hold;
        }
        "yawn" => {
            s.yawn = beat;
            s.squint = hold;
            s.nod = -0.48 * beat;
            s.sit = hold;
        }
        _ => {}
    }
    s
}

pub fn clip_state(index: usize, u: f64, heading: f64) -> Pose {
    let (name, _, duration) = CLIPS[index];
    let run = match name {
        "run" => 1.,
        "walk" => 0.48,
        _ => 0.,
    };
    pose(
        Pose {
            t: u * duration,
            phase: u * TAU,
            run,
            heading,
            ..Pose::default()
        },
        name,
        u,
    )
}

pub fn cycles(name: &str) -> f64 {
    match name {
        "run" => 4.,
        "walk" => 2.,
        _ => 1.,
    }
}

pub struct Player {
    current: Option<usize>,
    began: f64,
    was_sleeping: bool,
    previous_tap: f64,
    still_since: f64,
    last_action: u64,
    last_auto: f64,
    idle_count: usize,
    preview: bool,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            current: None,
            began: 0.,
            was_sleeping: false,
            previous_tap: 0.,
            still_since: 0.,
            last_action: 0,
            last_auto: -10.,
            idle_count: 0,
            preview: false,
        }
    }
}

impl Player {
    fn play(&mut self, name: &str, now: f64) {
        self.current = CLIPS.iter().position(|v| v.0 == name);
        self.began = now;
    }
    pub fn sample(&mut self, s: Pose, action: Option<usize>, serial: u64) -> Pose {
        let now = s.t;
        if !s.sleep && self.was_sleeping && s.run < 0.45 {
            self.play("wake", now)
        }
        if s.sleep || s.run > 0.08 {
            self.still_since = now
        }
        let idle = now - self.still_since;
        let interrupted = self.current.is_some_and(|i| {
            matches!(CLIPS[i].0, "sit" | "yawn" | "lookAround" | "sniff" | "wake")
        });
        if !self.preview && (s.sleep || (s.run > 0.4 && interrupted)) {
            self.current = None
        }
        if !s.sleep && self.current.is_none() && idle > 1.3 && now - self.last_auto > 4. {
            self.play(
                ["lookAround", "sniff", "sit", "yawn"][self.idle_count % 4],
                now,
            );
            self.idle_count += 1;
            self.last_auto = now;
        }
        if !self.preview && s.tap > self.previous_tap + 0.05 && !s.sleep {
            self.play(
                if self.previous_tap > 0.15 {
                    "doubleSwat"
                } else {
                    "swat"
                },
                now,
            );
        }
        self.previous_tap = s.tap;
        self.was_sleeping = s.sleep;
        if let Some(i) = action.filter(|&i| i < CLIPS.len() && serial != self.last_action) {
            self.current = Some(i);
            self.began = now;
            self.last_action = serial;
            self.preview = true;
        }
        let Some(i) = self.current else { return s };
        let (name, _, duration) = CLIPS[i];
        let end = duration * if self.preview { cycles(name) } else { 1. };
        let elapsed = now - self.began;
        if elapsed >= end || (self.preview && action.is_none()) {
            self.current = None;
            self.preview = false;
            return s;
        }
        let u = (elapsed / duration).fract();
        if self.preview {
            let mut value = clip_state(i, u, s.heading);
            if name != "nap" {
                value.rest = s.rest * (1. - smooth(elapsed.min(end - elapsed) / 0.17))
            }
            value.t = now;
            return value;
        }
        pose(Pose { tap: 0., ..s }, name, u)
    }
}
