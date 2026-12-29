//! A little flock and two garden insects. The camera and yaw are shared with
//! the other pets. Birds waddle on planted feet, bugs tuck six legs to fly.
use super::*;

pub(super) fn rig(id: &str, s: &Pose) -> Model {
    let mut parts = Parts(Vec::with_capacity(48));
    let bird = matches!(id, "penguin" | "cockatiel");
    let heading = s.heading + s.turn;
    let joy = (s.tap * PI).sin();
    let breath = (3.05 * s.t).sin();
    let bounce = if bird {
        -1.7 * (2. * s.phase).cos() * s.run
    } else {
        let hover = (s.t * 5.3 + s.phase * 0.15).sin();
        (2.2 * hover + 3. * s.run) * (1. - s.rest)
    };
    let camera = Frame {
        origin: DVec3::ZERO,
        basis: rx(0.37),
    };
    let height = bounce + 4. * joy + 0.65 * breath + 0.8 * s.leap
        - 4.2 * s.crouch
        - 2.8 * s.sit
        - if bird { 4. * s.rest } else { 10. * s.rest };
    let root = camera.at(0., height, 0.).rotated(rz(s.bank) * ry(heading));
    let roll = s.lean
        + 0.02 * (s.t * 1.85).sin()
        + s.run * s.phase.sin() * if id == "penguin" { 0.24 } else { 0.105 };
    let base = root.at(3. * s.sway, 0., 0.).rotated(rz(roll));
    let pitch = -0.25
        + 0.17 * (1. - heading.cos())
        + 0.09 * s.look
        + s.nod
        + 0.31 * s.bow
        + 0.24 * s.curl
        + 0.22 * s.rest
        - 0.16 * joy;
    let head_rotation = ry(s.peek + s.gaze + 0.04 * (1.7 * s.t).sin())
        * rx(pitch)
        * rz(s.tilt - roll * 0.45 + 0.05 * (1.85 * s.t + 0.3).sin() - 0.14 * s.rest);
    let (body, head) = if bird {
        let penguin = id == "penguin";
        let body = base
            .at(0., -12., -4.)
            .rotated(rx(0.3 * s.bow - 0.27 * s.sit + s.run * 0.12));
        let head = base
            .at(0., if penguin { 9. } else { 6. }, 5.)
            .at(
                0.,
                -9. * s.rest - 3. * s.crouch - 9. * s.bow - 4. * s.curl + 0.5 * breath,
                5. * s.bow + 4. * s.rest + 2. * s.run - 3. * s.curl,
            )
            .rotated(head_rotation);
        bird_rig(&mut parts, s, penguin, body, head, root);
        (body, head)
    } else {
        let bee = id == "bee";
        let body = base
            .at(0., if bee { -5. } else { 1. }, -10.)
            .rotated(ry(0.24 * s.wag) * rx(0.20 + 0.28 * s.run + 0.38 * s.bow - 0.27 * s.rest));
        let head = base
            .at(0., if bee { 4. } else { -4. }, 14.)
            .at(
                0.,
                -5. * s.rest - 2. * s.crouch - 6. * s.bow - 3. * s.curl + 0.5 * breath,
                4. * s.bow + 2. * s.rest - 6. * s.curl,
            )
            .rotated(head_rotation);
        insect_rig(&mut parts, s, bee, body, head, base);
        (body, head)
    };
    stars(&mut parts, head, s);
    Model {
        head: head.origin,
        body: body.origin,
        parts: parts.0,
    }
}

fn bird_rig(parts: &mut Parts, s: &Pose, penguin: bool, body: Frame, head: Frame, root: Frame) {
    let feathers = if penguin { 0x344768 } else { 0xacafc5 };
    let feet = if penguin { 0xff922b } else { 0xffb192 };
    let joy = (s.tap * PI).sin();
    let breath = (s.t * 3.05).sin();
    let width = if penguin { 19. } else { 16.5 };
    parts
        .ball(
            body,
            [width, 18. + breath * 0.4 - 3. * s.rest, 16.],
            feathers,
            0,
        )
        .taper = 0.13;
    parts
        .ball(
            body.at(0., -0.5, 7.3),
            [width * 0.82, 16.2 + breath * 0.37 - 3. * s.rest, 11.],
            if penguin { 0xfff9e9 } else { 0xe4e4ed },
            0,
        )
        .taper = 0.11;
    for i in SIDES {
        let tail = body.at(2.8 * i, -3., -12.).rotated(
            ry(i * 0.11 + s.wag) * rx(-1.47 + 0.21 * s.run * s.phase.sin() - 0.25 * s.rest),
        );
        let length = if penguin { 7. } else { 14. };
        parts
            .ball(
                tail.at(0., length * 0.76, 0.),
                [4.4, length, 3.4],
                feathers,
                0,
            )
            .taper = 0.28;
        let bat = if i > 0. { s.strike } else { s.other };
        let wave = if i < 0. { s.wave } else { 0. };
        // Rotate about the shoulder so flippers stay attached in a broad wave.
        let flap = if penguin {
            0.36 + 0.23 * s.phase.sin()
        } else {
            0.66 + 0.52 * (2. * s.phase).sin()
        };
        let spread = 0.27
            + s.run * flap
            + 1.32 * s.lift
            + 0.74 * joy
            + 1.98 * wave
            + 0.38 * s.fan * wave
            + 0.31 * bat
            - 0.22 * s.rest;
        let wing = body
            .at(i * (width - 1.7), 6., 0.)
            .rotated(
                rz(i * spread)
                    * rx(0.38 - 0.66 * wave - 1.92 * bat - 1.16 * s.reach - 1.68 * s.cover),
            )
            .at(-i * 6. * s.cover, -8., 0.);
        parts.ball(wing, [4.8, 13., 7.3], feathers, 0).taper = -0.19;
        if !penguin {
            parts
                .ball(wing.at(i * 3.3, -1.8, 0.), [1.8, 8.2, 4.8], 0xfffbf3, 0)
                .taper = -0.27;
        }
        let up = (i * s.phase.sin()).max(0.) * s.run;
        let foot = root.at(
            i * 8.,
            -29. + 5.5 * up + 3. * s.sit + 6. * s.lift + 11. * s.curl + 4. * s.rest,
            3. - i * s.phase.cos() * s.run * 7. + 5. * s.sit,
        );
        let web = foot.rotated(ry(0.2 * i) * rx(-0.45 * up));
        parts.ball(web, [6.1, 3.2, 8.5], feet, 0);
        for j in SIDES {
            parts.ball(web.at(j * 2.8, 0., 5.), [2.9, 2.65, 4.1], feet, 0);
        }
    }

    let size = [23., 20., 19.];
    if penguin {
        parts.ball(head, size, feathers, 0);
        // Split cream mask, with a dip at the centre of the forehead.
        for i in SIDES {
            parts.ball(
                head.at(7.2 * i, -3., 8.5).rotated(rz(-i * 0.09)),
                [13.2, 15.8, 10.7],
                0xfff9ed,
                0,
            );
        }
        face(parts, head.at(0., 0., 1.5), size, s, true);
        for i in SIDES {
            parts
                .ball(
                    head.at(i * 2., 18., -1.).rotated(rz(i * 0.73) * rx(-0.31)),
                    [2.9, 6.2, 3.3],
                    feathers,
                    0,
                )
                .taper = 0.25;
        }
    } else {
        parts.ball(head, size, 0xffe466, 0);
        face(parts, head, size, s, false);
        for i in SIDES {
            parts.ball(
                head.at(i * 15., -6.4, 13.1)
                    .rotated(ry(i * 0.62) * rx(0.29)),
                [5.45, 5.1, 1.95],
                0xff773d,
                0,
            );
        }
        // Three swept, springy plumes with a staggered recoil.
        for j in [-1., 0., 1.] {
            let swing = 0.09 * (5.2 * s.t + 0.67 * j).sin() + 0.19 * s.run * s.phase.sin();
            let crest = head.at(j * 2.8, 17., -1.).rotated(
                rz(0.30 - 0.27 * j + swing) * rx(-0.54 - 0.33 * s.rest - s.ears - 0.17 * j),
            );
            let length = if j == 0. { 11.3 } else { 8.4 };
            let plume = parts.ball(
                crest.at(0., length * 0.69, 0.),
                [3.8, length, 4.4],
                if j == 0. { 0xffdf36 } else { 0xffc331 },
                0,
            );
            plume.taper = 0.41;
            plume.curve = -3.1;
        }
    }
    let beak = head.at(0., -5., if penguin { 19.6 } else { 18.7 });
    let gape = s.yawn * 4.3 + joy * 2.;
    parts.ball(
        beak.at(0., -2. - gape, 0.)
            .rotated(rx(0.11 + 0.38 * s.yawn)),
        [4.4, 2.35, 4.],
        if penguin { 0xe9771f } else { 0xca8062 },
        0,
    );
    parts
        .ball(
            beak.rotated(rx(0.22)),
            if penguin {
                [6., 3.2, 5.4]
            } else {
                [4.6, 4.5, 4.7]
            },
            if penguin { 0xffae35 } else { 0xf0b28a },
            0,
        )
        .taper = if penguin { 0.12 } else { -0.29 };
}

fn insect_rig(parts: &mut Parts, s: &Pose, bee: bool, body: Frame, head: Frame, base: Frame) {
    let dark = if bee { 0x4d2b28 } else { 0x343046 };
    let joy = (s.tap * PI).sin();
    let breath = (s.t * 3.05).sin();
    let flight = (1. - s.rest) * (1. - s.curl);
    let flutter = (s.t * if bee { 24. } else { 15. } + s.phase).sin();
    if bee {
        parts.ball(body, [18., 16.2 + 0.43 * breath, 24.], 0xffbc1e, 11);
        parts
            .ball(
                body.at(0., 0., -24.).rotated(rx(-PI / 2.)),
                [3.4, 6.3, 3.4],
                dark,
                0,
            )
            .taper = 0.62;
    } else {
        parts.ball(body.at(0., -6., 0.), [21.5, 12.6, 22.], dark, 0);
        parts.ball(body, [22.6, 19. + 0.42 * breath, 23.7], 0xf64340, 12);
    }
    for i in SIDES {
        // Two pairs of overlapping blue wings for the bee. The ladybug
        // unfolds its flight wings from under the spotted shell at speed.
        let extension = if bee {
            1.
        } else {
            s.run.max(s.lift).max(s.reach).max(joy)
        };
        let flap = 0.60 + 0.43 * flutter;
        let hinge = body.at(i * 7., if bee { 10. } else { -5. }, 2.).rotated(
            rz(i * (flight * extension * flap - 0.13)) * ry(i * (0.68 - 0.56 * extension * flight)),
        );
        for j in 0..if bee { 2 } else { 1 } {
            let rear = j == 1;
            let l = if rear {
                12.
            } else if bee {
                17.
            } else {
                4. + 13. * extension * flight
            };
            let wing = hinge
                .rotated(ry(if rear { i * 0.84 } else { 0. }) * rx(-0.68))
                .at(i * l * 0.83, 0., 0.)
                .rotated(rz(-i * PI / 2.));
            parts
                .ball(
                    wing,
                    [if rear { 5.8 } else { 8.2 }, l, 3.2],
                    if rear { 0x89c6ec } else { 0xbdeffa },
                    0,
                )
                .taper = -0.24;
            parts.ball(
                wing.at(-1.6, l * 0.58, 2.47),
                [1.4, l * 0.24, 0.8],
                0xf8ffff,
                9,
            );
        }
        // Three legs per side. The forelegs gesture while the middle
        // and hind pairs alternately trail and tuck beneath the shell.
        for pair in 0..3 {
            let front = pair == 0;
            let wave = if front && i < 0. { s.wave } else { 0. };
            let bat = if front {
                if i > 0. {
                    s.strike
                } else {
                    s.other
                }
            } else {
                0.
            };
            let reach = if front { s.reach } else { 0. };
            let shy = if front { s.cover } else { 0. };
            let phase = s.phase + pair as f64 * PI;
            let x = if front { 12. } else { 15. };
            let y = if bee { -12. } else { -11. };
            let z = 7. - pair as f64 * 12.;
            let start = DVec3::new(x * i, y, z);
            let step = i * phase.sin() * s.run;
            let tip = DVec3::new(
                i * (x + 4. + 10. * wave + wave * 4. * s.fan + 5. * bat - 7. * shy - 2. * s.curl),
                y - 9.
                    + 4. * step
                    + 27. * wave
                    + 12. * bat
                    + 3. * s.rest
                    + 7. * s.curl
                    + 16. * shy
                    + 5. * s.lift,
                z + if front { 8. } else { -4. } + 16. * bat + 11. * reach + 14. * shy + 7. * wave
                    - 4. * s.run,
            );
            parts.limb(base, start, tip, 2.1, dark, 0);
            parts.ball(base.at(tip.x, tip.y, tip.z), [3.5, 3.25, 4.2], dark, 0);
        }
    }
    let size = if bee {
        [22., 19., 18.]
    } else {
        [20., 17.8, 17.]
    };
    if !bee {
        parts.ball(head, [21.6, 19.7, 17.8], dark, 0);
    }
    let mask = if bee { head } else { head.at(0., -1., 3.6) };
    parts.ball(mask, size, if bee { 0xffce32 } else { 0xffe0bb }, 0);
    face(parts, mask, size, s, true);
    for i in SIDES {
        let wobble = 0.12 * (3.5 * s.t + i).sin() + s.ears + 0.10 * s.run * s.phase.sin();
        let stalk = head
            .at(i * 7.8, 14., 0.)
            .rotated(rz(-i * (0.44 + wobble + 0.52 * s.rest)) * rx(-0.23 - 0.47 * s.run));
        parts.ball(stalk.at(0., 7., 0.), [1.35, 8.5, 1.35], dark, 0);
        parts.ball(stalk.at(0., 14., 0.), [3.35, 3.55, 3.35], dark, 10);
        parts.ball(stalk.at(-0.9, 15.3, 2.92), [0.74, 0.74, 0.51], CREAM, 9);
        let mouth = mask
            .at(i * 1.44, -5.4, size[2] - 0.48)
            .rotated(rz(i * 0.36));
        parts.ball(mouth, [2.02, 0.87, 0.81], DARK, 0);
    }
    let gape = joy.max(s.yawn);
    if gape > 0.02 {
        parts.ball(
            mask.at(0., -6.0 - 1.7 * gape, size[2] - 1.46),
            [3.15, 3.25 * gape, 1.46],
            0xb24249,
            0,
        );
    }
}
