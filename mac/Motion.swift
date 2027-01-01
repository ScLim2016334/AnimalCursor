import Foundation
import CoreGraphics

/// AppKit positions use positive y upward. Heading is yaw about the pet's up axis:
/// 0 faces the viewer (down the screen), +π/2 goes right, π goes up the screen.
struct Motion {
    static let side: CGFloat = 128
    var scale = 1.0
    var panelSide: CGFloat { Self.side * scale }
    private var gap: Double { 46 * scale }

    private(set) var center: CGPoint = .zero
    private(set) var run = 0.0
    private(set) var phase = 0.0
    private(set) var direction = 1
    private(set) var tap = 0.0
    private(set) var look = 0.0
    private(set) var sleeping = false
    private(set) var heading = 0.52
    private(set) var gaze = 0.0
    private(set) var rest = 0.0

    // Foot position on the sampled path, independent of the small clearance adjustment.
    private var foot = CGPoint.zero
    private var trail = [CGPoint]()
    private var next = 0
    private var remaining = 0.0
    private var speed = 0.0
    private var bearing = 0.52
    private var clearance = CGPoint.zero
    private var mouse: CGPoint?
    private var display: CGRect?
    private var lastTime = 0.0
    private var lastActivity = 0.0
    private var lastTap = -Double.infinity
    private var down = false

    private func delta(_ angle: Double) -> Double { atan2(sin(angle), cos(angle)) }

    private mutating func append(_ point: CGPoint) {
        let previous = trail.last ?? foot
        let length = hypot(point.x - previous.x, point.y - previous.y)
        guard length > 0.25 else { return }
        remaining += length
        trail.append(point)
    }

    // Spend a distance budget on consecutive segments. Even at high speed the pet
    // visits the bend of an L instead of steering diagonally through the corner.
    private mutating func advance(_ dt: Double) {
        let excess = max(0, remaining - gap)
        speed += (excess * 12 - speed) * (1 - exp(-33 * dt))
        var budget = min(excess, speed * dt)
        if excess < 0.2 { budget = excess }
        if budget >= excess { speed = 0 }
        while next < trail.count, budget > 0 {
            let dx = trail[next].x - foot.x, dy = trail[next].y - foot.y
            let length = hypot(dx, dy)
            let step = min(budget, length)
            if step >= length {
                foot = trail[next]
                next += 1
            } else {
                foot.x += dx * step / length
                foot.y += dy * step / length
            }
            remaining -= step
            budget -= step
        }
        if next >= 64 {
            trail.removeFirst(next)
            next = 0
        }
    }

    // Rest at the visible centre, discarding unfinished travel. A fresh segment
    // toward the live pointer is built on resume, with no replay of parked input.
    mutating func settle(at time: Double) {
        let dt = max(0.001, min(time - lastTime, 0.08))
        lastTime = time
        mouse = nil
        down = false
        lastTap = -.infinity
        tap = 0
        foot = center
        clearance = .zero
        trail.removeAll(keepingCapacity: true)
        next = 0
        remaining = 0
        speed = 0
        run *= exp(-15 * dt)
        gaze *= exp(-10 * dt)
        look *= exp(-10 * dt)
        bearing = Double(direction) * 0.52
        heading += delta(bearing - heading) * (1 - exp(-6 * dt))
        sleeping = true
        rest += (1 - rest) * (1 - exp(-4 * dt))
    }

    // Keep the sleeping pose and use the drop as the start of the next trail.
    // The panel has transparent padding, so only the pet needs to clear the edge.
    mutating func moveRestingPet(to proposed: CGPoint, in frame: CGRect) {
        guard sleeping else { return }
        let margin = min(44.0 * scale, frame.width / 2, frame.height / 2)
        let safe = frame.insetBy(dx: margin, dy: margin)
        center = CGPoint(x: min(safe.maxX, max(safe.minX, proposed.x)),
                         y: min(safe.maxY, max(safe.minY, proposed.y)))
        foot = center
        display = frame
    }

    mutating func step(at time: Double, pointer: CGPoint, pressed: Bool, frame: CGRect) {
        let dt = max(0.001, min(time - lastTime, 0.08))
        lastTime = time
        if pressed && !down { lastTap = time }
        if mouse != pointer || (pressed && !down) { lastActivity = time }
        mouse = pointer
        down = pressed
        tap = max(0, 1 - (time - lastTap) * 2)

        let inset = min(panelSide / 2, frame.width / 2, frame.height / 2)
        let safe = frame.insetBy(dx: inset, dy: inset)
        func bounded(_ point: CGPoint) -> CGPoint {
            CGPoint(x: min(safe.maxX, max(safe.minX, point.x)),
                    y: min(safe.maxY, max(safe.minY, point.y)))
        }
        let target = bounded(pointer)
        if display != frame {
            // Seed a short path into the pointer. Never connect disconnected displays.
            display = frame
            direction = target.x < safe.minX + gap ? -1 : 1
            foot = CGPoint(x: target.x - Double(direction) * gap, y: target.y)
            center = foot
            heading = Double(direction) * 0.52
            bearing = heading
            clearance = .zero
            trail.removeAll(keepingCapacity: true)
            next = 0
            remaining = 0
            speed = 0
            run = 0
            lastActivity = time
        }
        let previous = foot
        append(target)
        advance(dt)
        let dx = foot.x - previous.x, dy = foot.y - previous.y
        let travel = hypot(dx, dy)
        if travel > 0.08 {
            bearing = atan2(dx, -dy)
            if abs(dx) > 0.25 * travel { direction = dx > 0 ? 1 : -1 }
        }
        let idle = time - lastActivity

        // A hairpin or tight circle can leave a full gap of path inside a very
        // small area. Ease to the side only as the pointer stops. Keep that offset
        // out of the path itself so the next movement still follows the trace.
        let px = foot.x - pointer.x, py = foot.y - pointer.y
        let separation = hypot(px, py)
        var offset = CGPoint.zero
        if separation < 40 * scale && idle > 0.045 && travel / dt < 100 {
            let angle = separation > 5 ? atan2(py, px) : (direction > 0 ? Double.pi : 0)
            var end = bounded(CGPoint(x: pointer.x + 43 * scale * cos(angle), y: pointer.y + 43 * scale * sin(angle)))
            if hypot(end.x - pointer.x, end.y - pointer.y) < 38 * scale {
                end = bounded(CGPoint(x: pointer.x + (pointer.x < safe.midX ? 43 : -43) * scale, y: pointer.y))
            }
            offset = CGPoint(x: end.x - foot.x, y: end.y - foot.y)
        }
        let blend = 1 - exp(-15 * dt)
        clearance.x += (offset.x - clearance.x) * blend
        clearance.y += (offset.y - clearance.y) * blend
        center = bounded(CGPoint(x: foot.x + clearance.x, y: foot.y + clearance.y))

        // Distance drives the feet. Cap cadence during a fast desktop sweep.
        let activity = min(1, travel / dt / 170)
        run += (activity - run) * (1 - exp(-(activity > run ? 19 : 12) * dt))
        phase += min(23 * dt, travel * 2 * .pi / 58)
        let posing = idle > 0.72 && run < 0.04
        let targetYaw = posing ? Double(direction) * 0.52 : bearing
        let turn = delta(targetYaw - heading) * (1 - exp(-(posing ? 4.5 : 17) * dt))
        heading += max(-15 * dt, min(15 * dt, turn))
        sleeping = idle > 5
        rest += ((sleeping ? 1.0 : 0.0) - rest) * (1 - exp(-(sleeping ? 3.8 : 13) * dt))
        let towardPointer = atan2(pointer.x - center.x, center.y - pointer.y)
        let focus = (posing ? 0.34 : 1.0) * (1 - rest)
        let yaw = max(-0.55, min(0.55, delta(towardPointer - heading))) * focus
        gaze += (yaw - gaze) * blend
        let pitch = max(-1, min(1, (center.y - pointer.y) / 95)) * (1 - rest)
        look += (pitch - look) * blend
    }
}

/// A shake consists of four alternating strokes. Use travel in points instead
/// of a per-frame velocity threshold, so the same motion works at different rates.
struct HorizontalShake {
    private var previous: CGPoint?
    private var extreme = 0.0
    private var direction = 0.0
    private var reversals = 0
    private var lastStroke = 0.0
    private var horizontal = 0.0
    private var vertical = 0.0
    private var cooldownUntil = 0.0

    private mutating func begin(_ point: CGPoint, at now: Double) {
        previous = point
        extreme = point.x
        direction = 0
        reversals = 0
        lastStroke = now
        horizontal = 0
        vertical = 0
    }

    mutating func sample(_ point: CGPoint, at now: Double) -> Bool {
        guard now >= cooldownUntil else { return false }
        guard let last = previous, now - lastStroke <= 0.28 else {
            begin(point, at: now)
            return false
        }
        previous = point
        horizontal += abs(point.x - last.x)
        vertical += abs(point.y - last.y)
        let delta = point.x - extreme
        if direction * delta > 0 {
            extreme = point.x
            return false
        }
        // Ignore tiny changes of direction near the end of a swipe.
        guard abs(delta) >= 18 else { return false }
        if direction != 0 { reversals += 1 }
        direction = delta.sign == .minus ? -1 : 1
        extreme = point.x
        lastStroke = now
        guard reversals == 3 else { return false }
        // A fast loop also reverses horizontally. Count the whole path,
        // including its vertical sections, to leave those turns alone.
        let shake = horizontal > 2.25 * vertical
        begin(point, at: now)
        if shake {
            cooldownUntil = now + 2.2
            previous = nil
        }
        return shake
    }
}

#if NATIVE_PICKER
extension Motion {
    // Handoff to normal trail following must start at the last rendered foot.
    mutating func guided(_ g: Guide, _ pose: AnimalFrame, in frame: CGRect) {
        center = CGPoint(x: g.x, y: -g.y)
        foot = center
        display = frame
        mouse = nil
        down = false
        lastTime = pose.t
        lastActivity = pose.t
        lastTap = -.infinity
        tap = 0
        clearance = .zero
        trail.removeAll(keepingCapacity: true)
        next = 0
        remaining = 0
        speed = 0
        run = pose.run
        phase = pose.phase
        heading = pose.heading
        bearing = heading
        direction = sin(heading) < 0 ? -1 : 1
        gaze = pose.gaze
        look = pose.look
        rest = pose.rest
        sleeping = false
    }
}
#endif
