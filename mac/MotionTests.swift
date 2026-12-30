import Foundation
import CoreGraphics

@main
struct MotionTests {
    static func main() {
        checkShake()
        for percent in [50, 75, 100, 125, 150, 200] {
            var scaled = Motion()
            let frame = CGRect(x: 0, y: 0, width: 1200, height: 800)
            scaled.scale = Double(percent) / 100
            scaled.step(at: 0.1, pointer: CGPoint(x: 600, y: 400), pressed: false, frame: frame)
            precondition(abs(scaled.center.x - (600 - 46 * scaled.scale)) < 0.01)
            scaled.settle(at: 0.2)
            scaled.moveRestingPet(to: .zero, in: frame)
            precondition(scaled.center == CGPoint(x: 44 * scaled.scale, y: 44 * scaled.scale))
        }
        var pet = Motion()
        let primary = CGRect(x: 0, y: 80, width: 1200, height: 700)
        let left = CGRect(x: -1100, y: -200, width: 1100, height: 720)
        let position = CGPoint(x: 650, y: 380)
        var time = 0.0
        func step(_ cursor: CGPoint, dt: Double = 1 / 60, down: Bool = false, on display: CGRect = primary) {
            time += dt
            let previous = pet.heading
            pet.step(at: time, pointer: cursor, pressed: down, frame: display)
            let half = Motion.side / 2
            assert(display.contains(CGRect(x: pet.center.x - half, y: pet.center.y - half,
                                           width: Motion.side, height: Motion.side)))
            assert((-1...1).contains(pet.look) && (0...1).contains(pet.run))
            assert((-0.55...0.55).contains(pet.gaze) && (0...1).contains(pet.rest))
            assert(pet.phase.isFinite && pet.heading.isFinite)
            if dt < 0.1 && display == primary && time > 20 {
                assert(abs(pet.heading - previous) <= 15 * dt + 0.00001)
            }
        }
        func hold(_ p: CGPoint, frames: Int = 30) {
            for _ in 0..<frames { step(p) }
        }
        func close(_ actual: Double, _ expected: Double, _ tolerance: Double = 0.65) {
            assert(abs(actual - expected) < tolerance, "expected \(expected), got \(actual)")
        }
        step(position)
        assert(!pet.sleeping && pet.direction == 1 && pet.tap == 0)
        step(position, dt: 5.2)
        assert(pet.sleeping && pet.rest > 0 && pet.rest < 0.5)
        hold(position, frames: 95)
        assert(pet.rest > 0.99)
        step(position, down: true)
        assert(!pet.sleeping && pet.tap == 1 && pet.rest < 0.99)
        step(position, dt: 0.6, down: true)
        assert(pet.tap == 0)
        step(.zero, dt: 0.08)
        assert(pet.direction == -1 && pet.run > 0 && pet.phase > 0)
        step(CGPoint(x: -1099, y: -199), on: left)
        assert(pet.center.x < 0)
        hold(CGPoint(x: 1199, y: 779), frames: 200)
        assert(pet.run < 0.001 && pet.direction == 1)
        close(pet.center.x, primary.maxX - Motion.side / 2 - 46)
        close(pet.center.y, primary.maxY - Motion.side / 2)

        // Steady travel, stopping distance, and full reversals on both axes.
        pet = Motion()
        time = 30
        var p = CGPoint(x: 200, y: 330)
        step(p)
        for vector in [(5.0, 0.0), (-5, 0), (0, 5), (0, -5)] {
            let count = vector.1 == 0 ? 120 : 60
            for i in 0..<count {
                p.x += vector.0
                p.y += vector.1
                step(p)
                if i > 40 {
                    let gap = hypot(p.x - pet.center.x, p.y - pet.center.y)
                    assert((55...89).contains(gap))
                    assert((p.x - pet.center.x) * vector.0 + (p.y - pet.center.y) * vector.1 > 0)
                    close(sin(pet.heading), vector.0 / 5, 0.07)
                    close(cos(pet.heading), -vector.1 / 5, 0.07)
                }
            }
            hold(p)
            close(pet.center.x, p.x - 46 * vector.0 / 5)
            close(pet.center.y, p.y - 46 * vector.1 / 5)
        }
        hold(p, frames: 120)
        close(cos(pet.heading), cos(0.52), 0.01)

        // No cutting across a right-angle bend, even with timer jitter.
        for timing in [[1.0/30], [1.0/60], [1.0/120], [0.01, 0.03, 0.007, 0.021, 0.013]] {
            pet = Motion()
            p = CGPoint(x: 200, y: 300)
            step(p)
            var i = 0
            while p.x < 800 || p.y < 630 {
                let dt = timing[i % timing.count]
                if p.x < 800 { p.x = min(800, p.x + 600 * dt) }
                else { p.y = min(630, p.y + 600 * dt) }
                step(p, dt: dt)
                if pet.center.x < 799.99 { close(pet.center.y, 300, 0.01) }
                else { close(pet.center.x, 800, 0.01) }
                if p.y > 500 {
                    assert(p.y - pet.center.y > 55 && p.y - pet.center.y < 117)
                }
                i += 1
            }
            hold(p)
            close(pet.center.y, 584)
            close(pet.center.x, 800)
        }

        // Fold the last 46 points into a hairpin. Do not cover the resting pointer.
        for i in 1...23 { step(CGPoint(x: 800, y: 630 - i)) }
        p = CGPoint(x: 800, y: 607)
        hold(p, frames: 90)
        assert(hypot(p.x - pet.center.x, p.y - pet.center.y) > 38)

        // Long continuous circles exercise queue compaction and the ±π seam.
        for i in 0..<30000 {
            let angle = Double(i) / 38
            p = CGPoint(x: 600 + 200 * cos(angle), y: 410 + 200 * sin(angle))
            step(p)
            if i > 90 {
                close(hypot(pet.center.x - 600, pet.center.y - 410), 200, 0.1)
                assert((52...93).contains(hypot(p.x - pet.center.x, p.y - pet.center.y)))
            }
        }
        // Park mid-stride, stay still, then wake toward today's pointer.
        let anchor = pet.center
        for _ in 0..<150 {
            time += 1.0 / 60
            pet.settle(at: time)
            assert(pet.center == anchor)
        }
        assert(pet.sleeping && pet.rest > 0.99 && pet.run < 0.01)
        let destination = CGPoint(x: anchor.x - 245, y: anchor.y)
        step(destination)
        assert(!pet.sleeping && pet.center.x < anchor.x && pet.center.x > destination.x)
        hold(destination, frames: 80)
        close(pet.center.x, destination.x + 46)
        close(pet.center.y, destination.y)
        assert(pet.rest < 0.01)
        // A drop stays put as the nap continues, even across display boundaries.
        let before = pet.center
        pet.moveRestingPet(to: .zero, in: left)
        assert(pet.center == before)
        pet.settle(at: time + 0.01)
        pet.moveRestingPet(to: CGPoint(x: -2000, y: 1100), in: left)
        close(pet.center.x, left.minX + 44)
        close(pet.center.y, left.maxY - 44)
        let drop = CGPoint(x: left.midX, y: left.midY)
        pet.moveRestingPet(to: drop, in: left)
        for _ in 0..<120 {
            time += 1.0 / 60
            pet.settle(at: time)
            assert(pet.center == drop && pet.sleeping)
        }
        step(CGPoint(x: drop.x + 300, y: drop.y), on: left)
        assert(!pet.sleeping && pet.center.x > drop.x && pet.center.x < drop.x + 100)
        print("Passed drag, park, resume, horizontal, vertical, reversal, corner, frame pacing, clearance, circle, display, idle and tap checks")
    }

    static func checkShake() {
        func count(_ hz: Int, _ duration: Double, _ point: (Double) -> CGPoint) -> Int {
            var detector = HorizontalShake()
            var hits = 0
            for index in 0...Int(duration * Double(hz)) {
                let t = Double(index) / Double(hz)
                if detector.sample(point(t), at: t) { hits += 1 }
            }
            return hits
        }
        for hz in [30, 60, 120] {
            for sign in [-1.0, 1.0] {
                assert(count(hz, 1.8) { t in
                    CGPoint(x: sign * 72 * sin(t*24), y: 7 * cos(t*24))
                } == 1)
                assert(count(hz, 2) { t in
                    CGPoint(x: 72 * sin(t*24), y: sign * 72 * cos(t*24))
                } == 0)
            }
            assert(count(hz, 1) { CGPoint(x: 6 * sin(24 * $0), y: 0) } == 0)
            assert(count(hz, 2) { CGPoint(x: 0, y: 70 * sin(24 * $0)) } == 0)
            assert(count(hz, 3) { CGPoint(x: 70 * sin(5 * $0), y: 0) } == 0)
            assert(count(hz, 4) { CGPoint(x: 50 * sin(24 * $0), y: 0) } == 2)
        }
        print("Passed shake, circle, vertical, jitter, slow sweep and cooldown checks at 30/60/120 Hz")
    }
}
