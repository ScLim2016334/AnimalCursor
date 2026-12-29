//! Swimming rigs. The root follows the shared cursor heading while the flukes
//! and arms trail the body with a phase delay.
use super::*;

pub(super) fn rig(id: &str, s: &Pose) -> Model {
    let breath = (s.t * 2.7).sin();
    let joy = (PI * s.tap).sin();
    let root = Frame {
        origin: DVec3::ZERO,
        basis: rx(0.37),
    }
    .at(
        0.0,
        s.leap + 4.0 * joy + (1.0 - 0.75 * s.rest) * breath * 1.15,
        0.0,
    )
    .rotated(rz(s.bank) * ry(s.heading + s.turn));
    let mut parts = Parts(Vec::with_capacity(if id == "orca" { 28 } else { 56 }));
    let (head, body) = match id {
        "orca" => orca(&mut parts, root, s, joy),
        "octopus" => octopus(&mut parts, root, s, joy),
        _ => unreachable!("unknown ocean pet"),
    };
    stars(&mut parts, head, s);
    Model {
        head: head.origin,
        body: body.origin,
        parts: parts.0,
    }
}

// The white chin and eye patches sit on a blue-black melon. Pectoral fins
// pivot at the shoulders. A two-joint peduncle lifts the flukes as one pair.
fn orca(parts: &mut Parts, root: Frame, s: &Pose, joy: f64) -> (Frame, Frame) {
    const INK: u32 = 0x253858;
    const FIN: u32 = 0x1d304f;
    const MILK: u32 = 0xfff8e9;
    let (r, p, t) = (s.run, s.phase, s.t);
    let beat = |lag: f64| (p - lag).sin() * r + (2.5 * t - lag).sin() * (1.0 - r) * 0.36;
    let roll = s.lean + s.tilt * 0.48 + beat(0.0) * 0.09 + 0.28 * s.sway;
    let torso = root
        .at(
            s.sway * 3.0,
            -2.2 + 2.1 * beat(0.5) - s.rest * 12.0 - s.crouch * 5.0,
            -4.0,
        )
        .rotated(
            rz(roll) * ry(0.34 * s.peek) * rx(-0.13 * beat(0.0) - 0.36 * s.sit + 0.24 * s.bow),
        );
    parts.ball(torso, [17.8, 15.8, 23.0], INK, 6);
    let head = torso
        .at(0.0, 1.3 - s.bow * 4.0 - s.curl * 1.8, 13.5 + s.reach * 3.5)
        .rotated(
            ry(0.54 * s.peek + 0.66 * s.gaze)
                * rx(-0.19 + 0.11 * s.look + 0.7 * s.nod + 0.17 * s.rest - 0.19 * joy)
                * rz(s.tilt * 0.48),
        );
    let size = [23.4, 19.7, 21.0];
    parts.ball(head, size, INK, 6);
    for i in SIDES {
        // These tapered saddle patches remain legible in the side view.
        let patch = head
            .at(i * 19.2, 5.6, 10.0)
            .rotated(ry(i * 1.02) * rx(-0.31) * rz(-i * 0.42));
        parts.ball(patch, [7.1, 3.65, 1.55], MILK, 0);
    }
    face(parts, head, size, s, true);
    let open = s.yawn.max(joy);
    let chin = head.at(0.0, -7.9, 19.17).rotated(rx(0.42));
    parts.ball(chin, [3.45, 0.78 + 2.35 * open, 0.84], DARK, 0);
    for i in SIDES {
        parts.ball(
            chin.at(i * 3.27, 0.56, -0.23).rotated(rz(0.4 * i)),
            [1.98, 0.66, 0.78],
            DARK,
            0,
        );
    }
    if open > 0.1 {
        parts.ball(
            chin.at(0.0, -open, 0.67),
            [2.18, open * 1.13, 0.48],
            0xff8793,
            0,
        );
    }
    let dorsal = torso
        .at(0.0, 17.5, -8.5)
        .rotated(rx(-0.39 - s.rest * 0.4 + s.ears * 0.34));
    let fin = parts.ball(dorsal, [3.65, 13.2, 7.5], FIN, 0);
    fin.taper = 0.62;
    fin.curve = -2.6;
    for i in SIDES {
        let wave = if i > 0.0 { s.wave } else { 0.0 };
        let bat = if i > 0.0 { s.strike } else { s.other };
        let pivot = torso.at(i * 14.0, -3.5, 6.8);
        let fan = 1.91 + beat(0.7) * 0.24 + s.rest * 0.42
            - s.lift * 0.53
            - wave * (1.38 + 0.29 * s.fan)
            - bat * 0.54
            - 0.44 * s.cover;
        // Twist the paddle plane forwards for a swat, back for swimming.
        let sweep = -0.29 - 0.31 * r + 1.35 * bat + s.reach * 0.94 + s.cover * 1.53 + 0.3 * wave;
        let paddle = pivot.rotated(ry(-i * sweep) * rz(-i * fan));
        parts
            .ball(paddle.at(0.0, 9.6, 0.0), [4.25, 13.7, 7.35], FIN, 0)
            .taper = 0.16;
    }
    let tail = torso
        .at(0.0, 0.0, -15.0)
        .rotated(ry(-s.wag * 0.62 - s.curl * 0.65) * rx(0.37 + 0.48 * beat(1.3) + s.curl * 0.62));
    let trunk = tail.at(0.0, 0.0, -8.0).rotated(rx(-PI * 0.5));
    parts.ball(trunk, [10.3, 15.0, 9.1], INK, 0).taper = 0.48;
    let flukes = tail
        .at(0.0, 0.0, -18.0)
        .rotated(rx(0.27 + 0.56 * beat(2.1)));
    for i in SIDES {
        let blade = flukes
            .at(i * 8.2, 0.0, -3.0)
            .rotated(ry(i * 0.48) * rz(-i * 1.42));
        parts.ball(blade, [3.3, 11.4, 6.4], FIN, 0).taper = 0.33;
    }
    (head, torso)
}

fn octopus(parts: &mut Parts, root: Frame, s: &Pose, joy: f64) -> (Frame, Frame) {
    const CORAL: u32 = 0xff766e;
    const ARM: u32 = 0xf36265;
    let (r, p, t) = (s.run, s.phase, s.t);
    let pulse = r * p.sin() + (1.0 - r) * 0.23 * (3.0 * t).sin();
    let torso = root
        .at(
            3.0 * s.sway,
            -9.0 - 7.0 * s.rest - 3.0 * s.sit + 2.7 * pulse,
            0.0,
        )
        .rotated(rz(s.lean + 0.11 * pulse) * rx(-0.25 * r + 0.18 * s.bow));
    parts.ball(torso, [16.7, 11.1, 16.7], ARM, 0);
    let head = torso
        .at(
            0.0,
            16.5 - 6.0 * s.rest - 4.6 * s.crouch - 4.8 * s.bow,
            1.0 + 5.0 * s.bow,
        )
        .rotated(
            ry(0.86 * s.peek + s.gaze)
                * rx(-0.22 + 0.1 * s.look + s.nod + 0.19 * s.rest)
                * rz(s.tilt + 0.04 * (t * 2.0).sin()),
        );
    let size = [
        23.7 - pulse,
        21.9 + 1.6 * pulse - 2.0 * s.rest,
        21.6 - pulse,
    ];
    parts.ball(head, size, CORAL, 0);
    // Pale freckles wrap around the mantle and move with its breathing.
    for i in SIDES {
        for (az, el, radius) in [
            (0.57, 0.77, 2.7),
            (0.84, 0.63, 1.7),
            (1.09, 0.86, 1.35),
            (2.65, 0.35, 2.4),
        ] {
            let n = ry(i * az) * rx(-el);
            let at = DVec3::from_array(size) * (n * DVec3::Z);
            let spot = head.at(at.x, at.y, at.z).rotated(n);
            parts.ball(spot, [radius, radius * 0.9, 0.45], 0xffc49a, 0);
        }
    }
    face(parts, head, size, s, true);
    let open = s.yawn.max(joy);
    let lip = head.at(0.0, -6.2, 20.4 - pulse).rotated(rx(0.32));
    parts.ball(lip, [4.2, 3.25 + 1.25 * open, 2.5], 0xffa893, 0);
    parts.ball(
        lip.at(0.0, 0.0, 2.08),
        [2.18, 1.56 + 1.36 * open, 0.7],
        0x812f48,
        0,
    );
    // The two front arms can reach up independently. Their neighbours
    // paddle in sequence, and the distal segments trail each stroke.
    for k in 0..8 {
        let angle = (k as f64 + 0.5) * TAU / 8.0;
        let side = angle.sin().signum();
        let forward = k == 0 || k == 7;
        let reach = if forward { s.reach } else { 0.0 };
        let wave = if k == 1 { s.wave } else { 0.0 };
        let swat = match k {
            0 => s.strike,
            7 => s.other,
            _ => 0.0,
        };
        let cover = if forward { s.cover } else { 0.0 };
        let phase = angle * 2.0;
        let ripple = |lag: f64| {
            (1.0 - s.rest)
                * (r * (p + phase - lag).sin() + (1.0 - r) * 0.37 * (t * 3.1 + phase - lag).sin())
        };
        let shoulder = torso.rotated(ry(angle + 0.1 * ripple(0.0) + 0.25 * s.wag));
        let spread = 1.0 - 0.23 * s.curl + 0.1 * s.rest - 0.19 * r;
        let height = 4.6 * ripple(0.4) + 5.8 * s.lift + 13.0 * swat + 17.0 * wave + 15.0 * cover;
        let a = DVec3::new(0.0, -1.7, 10.4);
        let b = DVec3::new(
            0.0,
            -10.3 + height * 0.42,
            16.5 * spread + 3.0 * reach + 5.0 * swat + 4.0 * cover,
        );
        let c = DVec3::new(
            1.4 * side,
            -15.3 + height,
            23.0 * spread + 6.0 * reach + 9.0 * swat + 2.8 * wave + 1.5 * cover,
        );
        let d = DVec3::new(
            side * (2.8 + 4.1 * s.fan * wave),
            -13.0 + height + 2.8 * ripple(1.5) + 10.0 * wave + 8.5 * cover + 4.0 * s.curl,
            28.0 * spread + 9.0 * reach + 10.0 * swat - 2.0 * wave - 4.0 * cover,
        );
        parts.limb(shoulder, a, b, 6.45, ARM, 0);
        parts.limb(shoulder, b, c, 5.36, CORAL, 0);
        parts.limb(shoulder, c, d, 4.1, CORAL, 0);
        let pad = shoulder.at(d.x, d.y - 1.4, d.z + 2.6).rotated(rx(0.59));
        parts.ball(pad, [2.15, 1.95, 1.12], 0xffc4a7, 0);
    }
    (head, torso)
}
