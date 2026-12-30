//! Articulated miniatures matching pets.js. Joints are right-handed with +Y up,
//! +Z toward the viewer. Keep double precision until instance data is uploaded.
use crate::animation::Pose;
use glam::{DMat3, DVec3};
use std::f64::consts::{PI, TAU};

const CREAM: u32 = 0xfff3d9;
const DARK: u32 = 0x301c20;
const SIDES: [f64; 2] = [-1.0, 1.0];

pub struct Model {
    pub head: DVec3,
    pub body: DVec3,
    pub parts: Vec<Part>,
}

pub struct Part {
    pub basis: DMat3,
    pub origin: DVec3,
    pub size: DVec3,
    pub col: u32,
    pub mat: u32,
    pub taper: f64,
    pub curve: f64,
}

fn rx(angle: f64) -> DMat3 {
    DMat3::from_rotation_x(angle)
}
fn ry(angle: f64) -> DMat3 {
    DMat3::from_rotation_y(angle)
}
fn rz(angle: f64) -> DMat3 {
    DMat3::from_rotation_z(angle)
}

#[derive(Clone, Copy)]
struct Frame {
    origin: DVec3,
    basis: DMat3,
}

impl Frame {
    fn at(self, x: f64, y: f64, z: f64) -> Self {
        Self {
            origin: self.origin + self.basis * DVec3::new(x, y, z),
            ..self
        }
    }

    fn rotated(self, rotation: DMat3) -> Self {
        Self {
            basis: self.basis * rotation,
            ..self
        }
    }
}

struct Parts(Vec<Part>);

impl Parts {
    fn ball(&mut self, frame: Frame, size: [f64; 3], col: u32, mat: u32) -> &mut Part {
        self.0.push(Part {
            basis: frame.basis,
            origin: frame.origin,
            size: DVec3::from_array(size),
            col,
            mat,
            taper: 0.0,
            curve: 0.0,
        });
        self.0.last_mut().unwrap()
    }

    // Join a planted or swinging paw to the shoulder. Local +Y is the long axis.
    fn limb(
        &mut self,
        parent: Frame,
        start: DVec3,
        end: DVec3,
        radius: f64,
        col: u32,
        mat: u32,
    ) -> &mut Part {
        let delta = start - end;
        let len = delta.length();
        let rotation = rz(-delta.x.atan2(delta.y)) * rx((delta.z / len).asin());
        let mid = (start + end) * 0.5;
        let frame = parent.at(mid.x, mid.y, mid.z).rotated(rotation);
        self.ball(frame, [radius, len * 0.5 + radius * 0.76, radius], col, mat)
    }
}

mod monkey;
mod ocean;
mod sky;
mod snakes;

// Shared eye highlights, eyelids and cheek placement for the new species.
fn face(parts: &mut Parts, head: Frame, [w, h, d]: [f64; 3], s: &Pose, blush: bool) {
    let blink =
        (1. - ((s.t + 0.15) % 4.4 - 3.1).abs() * 10.).max(1. - (s.t % 7.7 - 6.1).abs() * 12.);
    let shut = blink
        .max(s.squint)
        .max(s.rest)
        .max((PI * s.tap).sin().min(1.));
    let scale = (w / 23.).max(0.75);
    for i in SIDES {
        let eye = head
            .at(i * 0.445 * w, -0.055 * h, 0.895 * d)
            .rotated(ry(i * 0.41));
        if shut > 0.79 {
            for j in SIDES {
                parts.ball(
                    eye.at(j * 1.43 * scale, 0., 0.57).rotated(rz(0.24 * j)),
                    [2.08 * scale, 1.0 * scale, 0.89],
                    DARK,
                    0,
                );
            }
        } else {
            let open = 1. - 0.88 * shut;
            parts.ball(
                eye.at(0., 0., 0.15),
                [3.28 * scale, 4.14 * scale * open, 2.12],
                0x24161c,
                10,
            );
            parts.ball(
                eye.at(-0.86 * scale, 1.34 * scale * open, 2.04),
                [1.1 * scale, 1.1 * scale * open, 0.56],
                0xffffff,
                9,
            );
            parts.ball(
                eye.at(scale, -0.97 * scale * open, 2.12),
                [0.48 * scale, 0.48 * scale * open, 0.33],
                0xffedd1,
                9,
            );
        }
        if blush {
            parts.ball(
                head.at(i * 0.62 * w, -0.32 * h, 0.728 * d)
                    .rotated(ry(i * 0.65) * rx(0.35)),
                [3.85 * scale, 1.8 * scale, 0.84],
                0xff968e,
                0,
            );
        }
    }
}
fn stars(parts: &mut Parts, head: Frame, s: &Pose) {
    if s.dizzy > 0. {
        for i in 0..3 {
            let a = s.t * 6. + i as f64 * TAU / 3.;
            parts.ball(
                head.at(a.cos() * 23., 25., a.sin() * 17.),
                [2.55 * s.dizzy; 3],
                0xffbe22,
                0,
            );
        }
    }
}

pub fn rig(id: &str, s: &Pose) -> Model {
    let [fur, coat, foot] = match id {
        "redpanda" => [0xf27833, 0x552e2c, 0x442323],
        "bunny" => [0xfff6ee, 0xfff4e9, 0xffe9dc],
        "otter" => [0xb77549, 0xab6741, 0x693d2c],
        "monkey" => [0xa55430, 0x984724, 0xffb879],
        "fox" => [0xff922b, 0xf68526, 0x56312a],
        "duck" => [0xffdf39, 0xffd22c, 0xff8c17],
        "capybara" => [0xdba160, 0xc58a53, 0x845134],
        "cockatiel" | "penguin" | "bee" | "ladybug" => return sky::rig(id, s),
        "orca" | "octopus" => return ocean::rig(id, s),
        "greensnake" | "cobra" => return snakes::rig(id, s),
        _ => panic!("unknown pet id: {id}"),
    };
    let panda = id == "redpanda";
    let bun = id == "bunny";
    let duck = id == "duck";
    let otter = id == "otter";
    let fox = id == "fox";
    let monkey = id == "monkey";
    let capy = id == "capybara";
    let (t, p, r, rest) = (s.t, s.phase, s.run, s.rest);
    let (sit, curl, bow, cover) = (s.sit, s.curl, s.bow, s.cover);
    let heading = s.heading + s.turn;
    let u = ((r - 0.52) / 0.45).clamp(0.0, 1.0);
    let gallop = u * u * (3.0 - 2.0 * u);
    let jump = s.leap * if bun { 0.72 } else { 1.0 };
    let joy = (PI * s.tap).sin();
    let breath = (3.05 * t).sin();
    let kick = p.sin();
    let bounce = (p * 2.0).cos();
    let bound = if bun {
        kick.max(0.0) * 10.0
    } else if duck {
        1.5 * bounce
    } else {
        -1.75 * bounce * (1.0 - gallop) + gallop * (2.7 * (p - 0.72).sin() + 1.5)
    };
    let bob = bound * r + joy * 5.0 + breath * 0.52 - 1.5 * r;
    let tilt = if duck { 0.18 } else { 0.045 };
    let camera = Frame {
        origin: DVec3::ZERO,
        basis: rx(0.37),
    };
    let root = camera
        .at(0.0, (if bun { -4.0 } else { 0.0 }) + jump, 0.0)
        .rotated(rz(s.bank) * ry(heading));
    let torso_roll = tilt * r * kick + 0.018 * (1.85 * t).sin() + s.lean;
    let torso_pitch =
        (if bun { 0.21 } else { 0.065 + 0.13 * gallop }) * r * p.cos() - 0.15 * rest - 0.52 * sit
            + 0.39 * bow;
    let body = root
        .at(
            s.sway * 4.0,
            -10.0 + bob - 6.0 * rest - 4.0 * s.crouch - 2.0 * sit,
            -5.0 - 2.0 * sit + 3.0 * curl,
        )
        .rotated(rz(torso_roll) * rx(torso_pitch));

    let mut parts = Parts(Vec::with_capacity(40));
    let body_len = match id {
        "duck" => 19.0,
        "bunny" => 15.0,
        "capybara" => 22.0,
        _ => 20.0,
    };
    let body_mat = match id {
        "redpanda" => 8,
        "capybara" => 0,
        _ => 7,
    };
    parts
        .ball(
            body,
            [
                if duck { 18.0 } else { 16.0 },
                15.4 + breath * 0.46 - 3.0 * rest,
                body_len,
            ],
            if panda { 0xb74923 } else { coat },
            body_mat,
        )
        .taper = 0.08;

    // A high plume, a striped brush, or a low swimmer's tail.
    if monkey {
        monkey::tail(&mut parts, body, s, coat);
    } else if panda || fox || otter {
        let tail_swing = s.wag + 0.98 * curl + (t * 2.5).sin() * 0.28 + (p - 0.8).sin() * r * 0.33;
        let bend = if otter {
            -1.8
        } else {
            -0.76 - 0.46 * r + 0.13 * (2.3 * t).cos() - rest * 0.48 + 0.12 * kick * r
        };
        let pivot = body
            .at(0.0, if otter { -3.0 } else { 0.0 }, -13.0)
            .rotated(ry(0.68 - 0.39 * r + tail_swing) * rx(bend));
        let (radius, col, mat, taper) = match id {
            "fox" => (10.3, fur, 4, 0.21),
            "redpanda" => (10.3, 0xff9238, 5, -0.14),
            _ => (6.0, coat, 0, 0.53),
        };
        let tail = parts.ball(pivot.at(0.0, 16.0, 0.0), [radius, 21.0, radius], col, mat);
        tail.taper = taper;
        tail.curve = if otter {
            1.6
        } else {
            -4.4 + 1.4 * (p - 0.85).sin() * r
        };
    } else if bun {
        parts.ball(body.at(0.0, 2.0, -15.0), [8.0, 7.8, 7.6], 0xfffaf3, 0);
    } else if duck {
        parts
            .ball(
                body.at(0.0, 4.0, -15.0).rotated(rx(-0.93)),
                [8.0, 12.0, 6.0],
                fur,
                0,
            )
            .taper = 0.4;
    }

    for i in SIDES {
        let paw_up = if i == 1.0 { s.wave } else { 0.0 };
        let bat = if i == 1.0 { s.strike } else { s.other };
        if duck {
            let wing_roll = i
                * (0.17
                    + joy * 0.9
                    + 0.13 * kick * r
                    + 1.05 * paw_up
                    + 0.48 * s.fan * paw_up
                    + bat
                    + s.lift
                    + s.lean);
            let wing = body
                .at(
                    (15.0 + 3.0 * bat) * i,
                    8.0 * paw_up + 5.0 * bat + 9.0 * cover,
                    -3.0 + 14.0 * cover + 11.0 * bat,
                )
                .rotated(rz(wing_roll) * rx(bat + 0.85 * cover + 0.6 * s.reach));
            parts.ball(wing, [5.0, 9.0, 13.0], 0xffe95a, 0);
            let heel = -28.0
                + joy * 5.0
                + (i * kick).max(0.0) * 6.0 * r
                + rest * 2.0
                + s.lift * 5.0
                + curl * 12.0
                + sit * 4.0;
            let step = -i * p.cos() * 8.0 * r;
            parts.limb(
                root,
                DVec3::new(i * 7.0, -15.0 + bob, -4.0),
                DVec3::new(i * 8.0, heel, step - 1.0),
                2.58,
                foot,
                0,
            );
            let web = root
                .at(8.0 * i, heel, step + 2.0)
                .rotated(ry(0.22 * i) * rx(-0.24 * i * kick * r));
            parts.ball(web, [6.3, 2.9, 9.0], foot, 0);
            continue;
        }
        for front in SIDES {
            // Blend staggered four-beat walking into a gathered bound.
            let fore = front == 1.0;
            let axis = if bun { front } else { i * front };
            let stagger = if axis < 0.0 { PI } else { 0.0 };
            let rear_lag = if fore { 0.0 } else { 0.78 };
            let stride = p + stagger + rear_lag;
            let progress = if bun {
                p + if fore { 0.0 } else { 0.82 }
            } else {
                stride + gallop * ((if fore { 0.0 } else { PI }) + i * 0.35 - stagger - rear_lag)
            };
            let lift = progress.sin().max(0.0) * r;
            let z0 = if fore { 7.0 } else { -16.0 };
            let hand = if fore && i == 1.0 { joy } else { 0.0 };
            let z = z0 + 2.0 - progress.cos() * r * (if bun { 9.0 } else { 8.75 })
                + hand * 12.0
                + rest * front * 5.0
                + if fore {
                    12.0 * s.reach + 20.0 * bat + 8.0 * paw_up + 23.0 * cover + 5.0 * bow
                        - 5.0 * curl
                } else {
                    10.0 * sit + 9.0 * curl
                };
            let y = -28.0
                + lift * 7.0
                + joy * 5.0
                + hand * 13.0
                + (if bun { bound * r * 0.64 } else { 0.0 })
                + rest * 1.2
                + s.lift * 7.0
                + curl * 14.0
                + if fore {
                    24.0 * paw_up + 14.0 * bat + 29.0 * cover
                } else {
                    0.0
                };
            let x = i
                * ((if bun && !fore { 11.0 } else { 9.0 })
                    + rest * 3.0
                    + hand * 3.0
                    + if fore {
                        paw_up * 10.0 + s.fan * 5.0 + bat * 3.0 + cover * 2.0
                    } else {
                        3.0 * sit
                    });
            if monkey && fore {
                let shoulder = DVec3::new(i * 10., -9. + bob - 6. * rest, z0);
                let wrist = DVec3::new(
                    x + i * (4. + 8. * paw_up - 4. * cover),
                    y + 9. * paw_up,
                    z + 3. * cover,
                );
                monkey::arm(&mut parts, root, shoulder, wrist, i, coat, foot);
                continue;
            }
            let paw = match id {
                "bunny" => fur,
                "capybara" => 0x925936,
                _ => foot,
            };
            let limb_col = match id {
                "redpanda" => foot,
                "fox" => fur,
                _ => coat,
            };
            parts.limb(
                root,
                DVec3::new(i * 9.0, -11.0 + bob - 6.0 * rest, z0),
                DVec3::new(x, y, z),
                if bun && !fore { 7.0 } else { 5.25 },
                limb_col,
                if fox { 8 } else { 0 },
            );
            let toe = root
                .at(x, y, z + 1.0)
                .rotated(rx(-0.38 * r * progress.sin() - hand));
            parts.ball(
                toe,
                [5.6, 4.65, if bun && !fore { 9.0 } else { 6.4 }],
                paw,
                0,
            );
        }
    }

    // Head leads the turn, glances toward the pointer and eases down for a nap.
    let head_yaw = s.peek + s.gaze + 0.04 * (1.7 * t).sin() * (1.0 - r);
    let profile = 1.0 - heading.cos();
    let pitch = s.nod + 0.31 * bow + 0.31 * curl - 0.25
        + 0.17 * profile
        + 0.09 * s.look
        + 0.035 * r * (2.0 * p - 0.44).sin()
        + rest * 0.29
        - joy * 0.16;
    let roll = s.tilt + torso_roll * 0.47 + 0.052 * (t * 1.85 + 0.3).sin() * (1.0 - r) + 0.14 * joy
        - 0.12 * rest;
    let head = root
        .at(
            0.0,
            (if bun { 7.0 } else { 9.0 }) + bob * 0.83 - 15.0 * rest - 2.0 * r + breath * 0.45
                - 9.0 * s.crouch
                - 12.0 * bow
                - 5.0 * curl
                + 2.0 * sit,
            11.0 + 4.0 * r + 4.0 * rest + 7.0 * bow - 6.0 * sit - 3.0 * curl,
        )
        .rotated(ry(head_yaw) * (rx(pitch) * rz(roll)));
    if monkey {
        monkey::head(&mut parts, head, s, fur);
        return Model {
            head: head.origin,
            body: body.origin,
            parts: parts.0,
        };
    }
    let width = match id {
        "capybara" => 23.0,
        "bunny" => 22.0,
        _ => 24.0,
    };
    let height = match id {
        "duck" => 21.0,
        "capybara" => 19.0,
        _ => 20.0,
    };
    let depth = if capy { 22.0 } else { 19.0 };
    let face_mat = match id {
        "redpanda" => 1,
        "fox" => 2,
        "otter" => 3,
        _ => 0,
    };
    parts
        .ball(head, [width, height, depth], fur, face_mat)
        .taper = 0.095;
    for i in SIDES {
        let flick = s.ears
            + 0.075 * (t * 4.6 + i).sin() * (t * 1.42 + i).cos().max(0.0).powi(6)
            + r * 0.05 * (p - 0.6).sin();
        if fox || panda {
            let ear = head
                .at(i * 15.0, 13.0, -1.0)
                .rotated(rz(-i * (0.48 + flick + rest * 0.45)) * rx(-0.19 - r * 0.33));
            parts
                .ball(
                    ear.at(0.0, 3.0, 0.0),
                    [9.0, if fox { 14.0 } else { 11.0 }, 6.0],
                    if panda { CREAM } else { fur },
                    0,
                )
                .taper = 0.43;
            parts
                .ball(
                    ear.at(0.0, 4.6, 3.1),
                    [6.0, if fox { 9.7 } else { 7.6 }, 3.4],
                    if panda { 0x693435 } else { 0x8e392a },
                    0,
                )
                .taper = 0.38;
            parts
                .ball(
                    ear.at(0.0, 4.4, 5.4),
                    [3.65, if fox { 5.2 } else { 4.0 }, 1.6],
                    0xf99487,
                    0,
                )
                .taper = 0.37;
        } else if bun {
            let ear = head.at(10.0 * i, 14.0, -1.0).rotated(
                rz(-i * (0.24 + flick + rest * 0.81))
                    * rx(-0.15 - 0.82 * r + 0.25 * r * (p - 0.5).cos() + 0.08 * i),
            );
            parts.ball(ear.at(0.0, 10.0, 0.0), [6.6, 16.7, 5.0], fur, 0);
            parts.ball(ear.at(0.0, 10.0, 3.0), [3.95, 12.8, 2.45], 0xffa6a2, 0);
        } else if !duck {
            let ear = head
                .at(
                    i * if capy { 14.0 } else { 19.0 },
                    if capy { 15.0 } else { 10.0 },
                    -4.0,
                )
                .rotated(rz(-i * 0.46 + flick));
            parts.ball(ear, [if capy { 4.7 } else { 6.0 }, 6.6, 4.3], coat, 0);
            parts.ball(
                ear.at(0.0, 0.25, 2.6),
                [3.35, 4.45, 2.0],
                if capy { 0x88472d } else { 0x783c30 },
                0,
            );
        }
    }
    if capy {
        let fruit = head.at(-2.0, 24.8, 1.0).rotated(rz(0.13 * kick * r));
        parts.ball(fruit, [8.2, 7.1, 8.0], 0xff8811, 0);
        parts.ball(
            fruit.at(4.0, 6.0, 0.0).rotated(rz(0.45)),
            [5.8, 1.8, 3.5],
            0x68aa34,
            0,
        );
    }
    if duck {
        parts
            .ball(
                head.at(-3.0, 18.0, 0.0).rotated(rz(0.64)),
                [3.4, 7.0, 3.8],
                fur,
                0,
            )
            .taper = 0.24;
        parts
            .ball(
                head.at(2.0, 18.0, -1.0).rotated(rz(-0.23)),
                [2.6, 6.0, 3.2],
                fur,
                0,
            )
            .taper = 0.27;
    }

    let blink = 0.0_f64
        .max(1.0 - (((t + 0.15) % 4.4) - 3.1).abs() * 10.0)
        .max(1.0 - ((t % 7.7) - 6.1).abs() * 12.0);
    let shut = s.squint.max(blink).max(rest).max((joy * 1.55).min(1.0));
    for i in SIDES {
        let ex = match id {
            "capybara" => 14.0,
            "duck" => 10.4,
            _ => 10.7,
        };
        let ey = if capy { 1.0 } else { -1.25 };
        let ez = depth * (1.0 - (ex / width).powi(2) - (ey / height).powi(2)).sqrt();
        let eye = head.at(i * ex, ey, ez).rotated(ry(i * 0.41));
        if shut > 0.79 || capy {
            for j in SIDES {
                let lid = eye.at(j * 1.4, 0.0, 0.57).rotated(rz(j * if joy > 0.38 {
                    -0.36
                } else {
                    0.22
                }));
                parts.ball(lid, [2.04, 1.03, 0.89], DARK, 0);
            }
        } else {
            let open = 1.0 - 0.88 * shut;
            parts.ball(
                eye.at(0.0, 0.0, 0.15),
                [3.28, 4.14 * open, 2.12],
                0x24161c,
                10,
            );
            parts.ball(
                eye.at(-0.86, 1.34 * open, 2.04),
                [1.1, 1.1 * open, 0.56],
                0xffffff,
                9,
            );
            parts.ball(
                eye.at(1.0, -0.97 * open, 2.12),
                [0.48, 0.48 * open, 0.33],
                0xffedd1,
                9,
            );
        }
        if !capy {
            let (bx, by) = (14.38, -6.75);
            let bz = depth * (1.0 - (bx / (width * 1.032)).powi(2) - (by / height).powi(2)).sqrt();
            let blush = head.at(i * bx, by, bz).rotated(ry(i * 0.56) * rx(0.27));
            parts.ball(
                blush,
                [3.89, 1.81, 0.77],
                if panda { 0xff967a } else { 0xff9c91 },
                0,
            );
        }
    }

    if duck {
        let bill = head
            .at(0.0, -7.5 - joy * 1.2 - s.yawn * 4.0, 18.8)
            .rotated(rx(0.12 + joy * 0.32));
        parts.ball(bill, [7.6, 2.25, 6.4], 0xf07118, 0);
        parts.ball(head.at(0.0, -5.1, 19.0), [8.2, 2.88, 7.4], 0xff9822, 0);
        for i in SIDES {
            parts.ball(
                head.at(i * 2.6, -3.25, 24.1),
                [0.56, 0.5, 0.86],
                0x904720,
                0,
            );
        }
    } else if capy {
        let snout = head.at(0.0, -7.0, 18.0);
        parts.ball(snout, [14.8, 10.1, 8.3], 0xab6139, 0);
        for i in SIDES {
            parts.ball(
                snout.at(i * 4.0, 2.0, 7.76),
                [1.23, 1.75, 0.88],
                0x442520,
                0,
            );
        }
        parts.ball(
            snout.at(0.0, -4.0, 7.51),
            [4.25, 0.74 + s.yawn * 2.3, 0.62],
            DARK,
            0,
        );
    } else {
        let mz = 18.4;
        let size = if bun { 0.78 } else { 1.0 };
        if joy > 0.25 || s.yawn > 0.05 {
            parts.ball(
                head.at(0.0, -9.0 - s.yawn * 2.0, mz + 2.7),
                [3.2 + s.yawn, joy.max(s.yawn) * 3.9, 1.9],
                0xdb585a,
                0,
            );
        }
        for i in SIDES {
            parts.ball(
                head.at(i * 3.31 * size, -6.43, mz),
                [5.5 * size, 4.4 * size, 4.1 * size],
                if bun { 0xfff5f0 } else { CREAM },
                0,
            );
            if otter {
                for j in SIDES {
                    parts.ball(
                        head.at(i * (6.12 + j * 0.66), -6.52 + j * 1.28, 21.78),
                        [0.59, 0.59, 0.51],
                        0x713627,
                        0,
                    );
                }
            }
            parts.ball(
                head.at(i * 1.38, -8.31, mz + 3.92 * size)
                    .rotated(rz(i * 0.24)),
                [1.72, 0.65, 0.61],
                DARK,
                0,
            );
        }
        let nose = head.at(
            0.0,
            -4.79 + (t * 13.0).sin() * if bun { 0.39 } else { 0.05 },
            mz + 4.04 * size,
        );
        let nose_width = match id {
            "otter" => 4.0,
            "bunny" => 2.04,
            _ => 2.95,
        };
        parts
            .ball(
                nose,
                [nose_width, if bun { 1.61 } else { 2.16 }, 1.94],
                if bun { 0xf17e7c } else { DARK },
                10,
            )
            .taper = -0.28;
    }
    if s.dizzy != 0.0 {
        for j in 0..3 {
            let a = t * 6.0 + (j as f64) * TAU / 3.0;
            let star = head.at(
                a.cos() * 23.0,
                if bun { 29.0 } else { 26.0 },
                a.sin() * 17.0,
            );
            parts.ball(star, [2.55 * s.dizzy; 3], 0xffbe22, 0);
        }
    }
    Model {
        head: head.origin,
        body: body.origin,
        parts: parts.0,
    }
}
