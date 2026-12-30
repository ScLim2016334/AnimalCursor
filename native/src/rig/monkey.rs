//! A small tree monkey. The shared quadruped gait drives the wrists and heels.
use super::*;

pub(super) fn tail(parts: &mut Parts, body: Frame, s: &Pose, coat: u32) {
    // A rising stem flows into an inward spiral. Keep the tip trailing the hips.
    let pivot = body.at(-3., -2., -14.).rotated(
        ry(0.96 + s.wag - 0.66 * s.run + 0.12 * (s.t * 2.1).sin() + 0.51 * s.rest)
            * rx(
                0.29 * s.sit - 0.28 * s.run - 0.42 * s.rest + 0.11 * (s.phase - 0.65).sin() * s.run
            ),
    );
    let tuck = 1. - 0.48 * s.curl;
    let mut point = DVec3::ZERO;
    for k in 1..=25 {
        let u = k as f64 / 25.;
        let curl = (u - 0.31).max(0.) / 0.69;
        let a = 1.17 * (u.min(0.31) / 0.31).powi(2)
            + 3.25 * curl
            + 1.86 * curl * curl
            + u * (0.24 * (s.t * 2.6 - 2.8 * u).sin() + 0.29 * s.run * (s.phase - 2.4 * u).sin());
        let length = (3.27 - 1.66 * curl) * tuck;
        let next = point + DVec3::new(-0.22 * u, length * a.sin(), -length * a.cos());
        // Overlap the narrow segments so the outline stays continuous at the tip.
        parts
            .limb(pivot, point, next, 3.85 - 0.66 * u, coat, 0)
            .size
            .y += 1.12;
        point = next;
    }
    parts.ball(pivot.at(point.x, point.y, point.z), [3.22; 3], coat, 0);
}

pub(super) fn arm(
    parts: &mut Parts,
    root: Frame,
    shoulder: DVec3,
    wrist: DVec3,
    side: f64,
    coat: u32,
    palm: u32,
) {
    let elbow = (shoulder + wrist) * 0.5 + DVec3::new(side * 3., -1.8, -4.);
    parts.limb(root, shoulder, elbow, 4.6, coat, 0);
    parts.limb(root, elbow, wrist, 4.1, coat, 0);
    let hand = root
        .at(wrist.x, wrist.y, wrist.z + 1.4)
        .rotated(rz(-side * 0.25));
    parts.ball(hand, [4.65, 4.3, 5.1], palm, 0);
    parts.ball(hand.at(-side * 3.2, 0.9, 2.1), [2.1, 2.4, 2.2], palm, 0);
}

pub(super) fn head(parts: &mut Parts, head: Frame, s: &Pose, fur: u32) {
    let size = [23., 21., 19.];
    parts.ball(head, size, fur, 15);
    // Round ears with recessed peach linings, and a pair of swept tufts.
    for i in SIDES {
        let twitch = 0.075 * (s.t * 4. + i).sin() + 0.16 * s.run * (s.phase - 0.5).sin();
        let ear = head
            .at(i * 22.1, 1.9, -1.7)
            .rotated(ry(i * (0.32 + twitch + s.ears + 0.32 * s.rest)));
        parts.ball(ear, [10.3, 10.6, 5.7], fur, 0);
        parts.ball(ear.at(i * 0.7, 0., 2.5), [7.2, 7.45, 3.65], 0xffae81, 0);
        let tuft = head
            .at(i * 2.6, 19.3, 0.8)
            .rotated(rz(0.68 - i * 0.11 + s.ears * 0.4) * rx(-0.26));
        parts.ball(tuft, [4.3, 7.6 - i, 3.8], fur, 0).taper = 0.52;
    }
    face(parts, head, size, s, true);
    parts.ball(head.at(0., -7.4, 17.1), [10., 6.7, 4.6], 0xffda9f, 0);
    for i in SIDES {
        parts.ball(
            head.at(i * 1.55, -5.0, 21.32).rotated(rz(-i * 0.24)),
            [0.85, 1.08, 0.6],
            0x65301f,
            0,
        );
    }
    let open = s.yawn.max((PI * s.tap).sin());
    if open > 0.1 {
        parts.ball(
            head.at(0., -9.8, 21.24),
            [3.3, 3.9 * open, 1.1],
            0x5d2426,
            0,
        );
        parts.ball(
            head.at(0., -9.8 - 1.8 * open, 22.),
            [2.45, 1.55 * open, 0.6],
            0xf47676,
            0,
        );
    } else {
        for i in SIDES {
            parts.ball(
                head.at(i * 1.88, -9.2, 21.45)
                    .rotated(ry(i * 0.12) * rz(i * 0.33)),
                [2.35, 0.72, 0.58],
                DARK,
                0,
            );
        }
    }
    stars(parts, head, s);
}
