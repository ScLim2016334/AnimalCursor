//! A raised neck blends into a coiled resting body. As forward speed rises,
//! the coil opens out into a travelling lateral wave.
use super::*;

pub(super) fn rig(id: &str, s: &Pose) -> Model {
    let cobra = id == "cobra";
    let (skin, back, accent) = if cobra {
        (0x7472cc, 0x51459d, 0xffbf4b)
    } else {
        (0x88df67, 0x52c577, 0xc9f576)
    };
    let mut parts = Parts(Vec::with_capacity(64));
    let (t, rest, r) = (s.t, s.rest, s.run);
    let joy = (PI * s.tap).sin();
    let breath = (3.05 * t).sin();
    let wave = (s.phase + 0.9).sin() * r;
    let arch = if cobra { 3. } else { 0. };
    let root = Frame {
        origin: DVec3::ZERO,
        basis: rx(0.37),
    }
    .at(0., s.leap * 0.82 + joy * 4., 0.)
    .rotated(rz(s.bank) * ry(s.heading + s.turn));
    let strike = s.strike + s.other;
    let x = (1. - rest)
        * (2.4 * (1.7 * t).sin()
            + s.wave * (6. + 4. * s.fan)
            + 4. * s.sway
            + 5. * (s.strike - s.other))
        + 3. * wave;
    let y = 8. + arch + 0.72 * breath
        - 6. * r
        - 16. * rest
        - 7. * s.crouch
        - 10. * s.bow
        - 4. * s.curl
        - 4. * s.cover
        + 2. * s.lift
        + 4. * s.sit
        - 3. * strike;
    let z = 10. + 7. * r + 4. * rest + 7. * s.reach + 9. * strike - 3. * s.sit;
    let head = root.at(x, y, z).rotated(
        ry(s.peek + s.gaze + 0.08 * wave)
            * rx(-0.22 + s.nod + 0.11 * s.look + 0.23 * rest + 0.22 * s.bow)
            * rz(s.tilt + s.lean + 0.065 * (t * 1.7).sin() + 0.075 * wave),
    );

    // The neck follows the base of the skull even on a sudden forward strike.
    let base = DVec3::new(0., -20. + s.curl * 8., 2.);
    let neck = DVec3::new(x, y - 5., z - 5.);
    for j in 0..5 {
        let u = j as f64 / 4.;
        let c = base.lerp(neck, u) + DVec3::new(0., 0., -5. * (u * PI).sin());
        let radius = 9.4 - u * 1.6;
        parts.ball(
            root.at(c.x, c.y, c.z),
            [radius, radius + 0.6, radius],
            back,
            0,
        );
        parts.ball(
            root.at(c.x, c.y, c.z + radius * 0.56),
            [radius * 0.79, radius * 0.8, radius * 0.59],
            CREAM,
            0,
        );
    }
    let unfurl = (r * 1.15 + 0.4 * s.reach).min(1.) * (1. - s.curl);
    let body = root.at(0., -20., -6.);
    for j in 1..=22 {
        // Bring the rings closer together where the tail tapers. Even at the
        // top of a wave the narrow tip must stay attached to its neighbour.
        let f = j as f64 / 22.;
        let u = f + 0.58 * f.powi(5) * (1. - f);
        let a = TAU * 1.14 * u;
        let coil = DVec3::new(26. * a.sin(), -21. - 2. * u, 2. + 15. * (a.cos() - 1.));
        let slither = DVec3::new(
            13. * (u * 8.3 - s.phase).sin() * (u * 4.).min(1.),
            -21.,
            2. - 50. * u,
        );
        let mut c = coil.lerp(slither, unfurl);
        let tip = u.powi(3);
        c.x += tip * (s.wag * 11. + 3. * (t * 2.7).sin() + 6. * s.sway);
        c.y += s.curl * 10. + tip * (4. + 4. * (t * 2.5).sin() + 18. * s.wave + 6. * s.lift);
        c.z += 5. * s.curl * u;
        let size = 10.3 - 7.45 * u.powf(2.8);
        let segment = root.at(c.x, c.y, c.z);
        parts.ball(
            segment,
            [size, size * 0.92, size],
            if cobra && (j == 19 || j == 22) {
                accent
            } else {
                back
            },
            0,
        );
        if j % 4 == 2 {
            parts.ball(
                segment.at(0., size * 0.82, 0.),
                [size * 0.43, size * 0.17, size * 0.39],
                accent,
                0,
            );
        }
    }
    if cobra {
        // Paired hood lobes and gold eyespots flare as the cobra raises its head.
        let hood = root
            .at(x * 0.78, y - 7., z - 10.)
            .rotated(rz(s.lean + s.tilt * 0.55));
        for i in SIDES {
            let lobe = hood
                .at(i * (15.5 - 5. * rest + 2. * s.ears), 0., 0.)
                .rotated(rz(-i * (0.52 - 0.23 * rest + 0.12 * s.wave)) * ry(-i * 0.26));
            parts.ball(lobe, [13., 21., 6.], accent, 0).taper = -0.16;
            parts
                .ball(lobe.at(0., 0., 1.15), [11.6, 19.2, 5.8], back, 0)
                .taper = -0.16;
            parts.ball(lobe.at(i * 6., 2., 6.), [3.6, 5.9, 1.3], accent, 0);
            parts.ball(lobe.at(i * 6., 2., 6.98), [1.95, 3.45, 0.88], 0x352554, 0);
        }
    }
    let size = [22.5, 17.6 + breath * 0.18, 18.7];
    parts.ball(head, size, skin, if cobra { 14 } else { 13 });
    face(&mut parts, head, size, s, true);
    for i in SIDES {
        parts.ball(
            head.at(i * 2.4, -2., 18.52),
            [0.65, 0.88, 0.45],
            if cobra { 0x473477 } else { 0x438352 },
            0,
        );
    }
    let mouth = head.at(0., -6.1, 17.7);
    parts.ball(mouth, [3.55, 0.66 + 3.3 * s.yawn, 1.04], DARK, 0);
    let flick = (((t * 3.2).sin() - 0.6) * 2.5)
        .clamp(0., 1.)
        .max(strike)
        .max(joy)
        * (1. - rest)
        * (1. - s.yawn);
    if flick > 0.025 {
        let tongue = mouth
            .at(0., 0., 0.6)
            .rotated(rx(0.56 + 0.16 * (t * 20.).sin()));
        parts.ball(
            tongue.at(0., 0., 3.4 * flick),
            [1.08, 0.67, 3.8 * flick],
            0xfe607f,
            0,
        );
        for i in SIDES {
            parts
                .ball(
                    tongue
                        .at(i * 0.96 * flick, 0., 7.5 * flick)
                        .rotated(ry(i * 0.52)),
                    [0.62, 0.48, 2.22 * flick],
                    0xfe607f,
                    0,
                )
                .taper = 0.24;
        }
    }
    stars(&mut parts, head, s);
    Model {
        head: head.origin,
        body: body.origin,
        parts: parts.0,
    }
}
