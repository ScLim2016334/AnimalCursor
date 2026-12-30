import AppKit
import QuartzCore

/// An unpainted AppKit view above Metal. Accept the first click even when
/// another app is active. Only the parked panel receives mouse events.
@MainActor
final class RestingPetView: NSView {
    var movePet: ((CGPoint, CGPoint) -> Void)?
    private var grab: CGPoint?

    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }
    override var mouseDownCanMoveWindow: Bool { false }

    override func resetCursorRects() {
        super.resetCursorRects()
        if window?.ignoresMouseEvents == false {
            addCursorRect(bounds, cursor: .openHand)
        }
    }

    override func mouseDown(with event: NSEvent) {
        guard let window, !window.ignoresMouseEvents else { return }
        let point = event.locationInWindow
        grab = CGPoint(x: point.x - bounds.midX, y: point.y - bounds.midY)
        NSCursor.closedHand.set()
    }

    override func mouseDragged(with event: NSEvent) {
        guard let window, let grab, !window.ignoresMouseEvents else { return }
        let point = window.convertPoint(toScreen: event.locationInWindow)
        movePet?(CGPoint(x: point.x - grab.x, y: point.y - grab.y), point)
    }

    override func mouseUp(with event: NSEvent) {
        guard grab != nil else { return }
        mouseDragged(with: event)
        grab = nil
        NSCursor.openHand.set()
    }

    func cancelDrag() {
        if grab != nil { NSCursor.arrow.set() }
        grab = nil
    }
}

@MainActor
final class Companion: NSObject, NSApplicationDelegate {
    private let pets: [(String, String)] = {
        var list: [(String, String)] = []
        while let id = ac_pet(Int32(list.count), false), let name = ac_pet(Int32(list.count), true) {
            list.append((String(cString: id), String(cString: name)))
            ac_release_string(id)
            ac_release_string(name)
        }
        return list
    }()
    private var picker: PetPicker?
    private var active = 0
    private var paused = false
    private var parked = false
    private var shortcuts: Shortcuts!
    private var petItems: [NSMenuItem] = []
    private var restItem: NSMenuItem!
    private var pauseItem: NSMenuItem!
    private var menuItem: NSStatusItem!
    private var panel: NSPanel!
    private let layer = CAMetalLayer()
    private var engine: UnsafeMutableRawPointer?
    private var clips: [String: Int32] = [:]
    private var dragSurface: RestingPetView!
    private var timer: Timer?
    private var motion = Motion()
    private let sizeOptions = [50, 75, 100, 125, 150, 200]
    private let sizeMenu = NSMenu(title: "Animal size")
    private let testing = CommandLine.arguments.contains("--smoke-test")
    private var lastFrame = -Double.infinity
    private var lastYaw = 0.0
    private var action = ""
    private var serial = 0
    private var animateUntil = 0.0
    private var localNap = false
    private var slowClock = false
    private var shake = HorizontalShake()
    private var clipDurations: [String: Double] = [:]
    private var screenRects: [(bounds: CGRect, visible: CGRect)] = []

    func applicationDidChangeScreenParameters(_ notification: Notification) {
        screenRects.removeAll()
        shake = HorizontalShake()
    }
    private let start = ProcessInfo.processInfo.systemUptime

    func applicationDidFinishLaunching(_ notification: Notification) {
        shortcuts = Shortcuts { [weak self] key in
            switch key {
            case .rest: self?.toggleRest()
            case .next: self?.nextPet()
            case .picker: self?.showPicker()
            }
        }
        let menu = NSMenu()
        menu.autoenablesItems = false
        restItem = menu.addItem(withTitle: "Rest here", action: #selector(toggleRest), keyEquivalent: "")
        restItem.target = self
        pauseItem = menu.addItem(withTitle: "Pause and hide", action: #selector(togglePause(_:)), keyEquivalent: "p")
        pauseItem.target = self
        menu.addItem(.separator())
        menu.addItem(withTitle: "Choose an animal…" + shortcuts.label(.picker),
                     action: #selector(showPicker), keyEquivalent: "").target = self
        let list = NSMenu(title: "All animals")
        for (index, pet) in pets.enumerated() {
            let item = list.addItem(withTitle: pet.1, action: #selector(selectPet(_:)), keyEquivalent: "")
            item.target = self
            petItems.append(item)
            item.tag = index
            item.state = index == active ? .on : .off
        }
        menu.addItem(withTitle: "All animals", action: nil, keyEquivalent: "").submenu = list
        menu.addItem(withTitle: "Next animal" + shortcuts.label(.next), action: #selector(nextPet), keyEquivalent: "").target = self
        menu.addItem(.separator())
        let savedSize = testing ? 100 : UserDefaults.standard.integer(forKey: "animalSizePercent")
        let percent = sizeOptions.contains(savedSize) ? savedSize : 100
        motion.scale = Double(percent) / 100
        for value in sizeOptions {
            let title = value == 100 ? "100% (Default)" : "\(value)%"
            let item = sizeMenu.addItem(withTitle: title, action: #selector(selectSize(_:)), keyEquivalent: "")
            item.tag = value
            item.target = self
            item.state = value == percent ? .on : .off
        }
        menu.addItem(withTitle: sizeMenu.title, action: nil, keyEquivalent: "").submenu = sizeMenu
        let actions = NSMenu(title: "Animations")
        var index: Int32 = 0
        while let id = ac_clip(index, false), let label = ac_clip(index, true) {
            defer { ac_release_string(id); ac_release_string(label) }
            let key = String(cString: id), title = String(cString: label)
            clips[key] = index
            clipDurations[key] = ac_duration(index)
            index += 1
            let item = actions.addItem(withTitle: title, action: #selector(playClip(_:)), keyEquivalent: "")
            item.representedObject = key
            item.target = self
        }
        menu.addItem(withTitle: "Animations", action: nil, keyEquivalent: "").submenu = actions
        menu.addItem(withTitle: "Open sprite sheet…", action: #selector(openSprites), keyEquivalent: "").target = self
        menu.addItem(.separator())
        menu.addItem(withTitle: "Quit AnimalCursor Native", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
        menuItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
        menuItem.menu = menu
        updateControls()

        let rect = NSRect(x: 0, y: 0, width: motion.panelSide, height: motion.panelSide)
        panel = NSPanel(contentRect: rect, styleMask: [.borderless, .nonactivatingPanel],
                        backing: .buffered, defer: false)
        panel.isOpaque = false
        panel.backgroundColor = .clear
        panel.hasShadow = false
        panel.ignoresMouseEvents = true
        panel.hidesOnDeactivate = false
        panel.level = .floating
        panel.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .ignoresCycle, .stationary]
        let container = NSView(frame: rect)
        layer.isOpaque = false
        layer.frame = rect
        layer.contentsScale = 320 / motion.panelSide
        layer.colorspace = CGColorSpace(name: CGColorSpace.sRGB)
        layer.drawableSize = CGSize(width: 320, height: 320)
        container.layer = layer
        container.wantsLayer = true
        dragSurface = RestingPetView(frame: rect)
        dragSurface.autoresizingMask = [.width, .height]
        dragSurface.movePet = { [weak self] center, pointer in
            guard let self, self.parked, !self.paused,
                  let screen = NSScreen.screens.first(where: { $0.frame.contains(pointer) }) ?? self.panel.screen
            else { return }
            self.motion.moveRestingPet(to: center, in: screen.visibleFrame)
            self.positionPanel()
        }
        container.addSubview(dragSurface)
        panel.contentView = container
        guard let renderer = ac_create(Unmanaged.passUnretained(layer).toOpaque()) else {
            graphicsError()
            return
        }
        engine = renderer
        follow()
        if CommandLine.arguments.contains("--smoke-test") {
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) { self.checkPreview() }
            DispatchQueue.main.asyncAfter(deadline: .now() + 10) { exit(2) }
        }
    }

    func applicationWillTerminate(_ notification: Notification) {
        timer?.invalidate()
        shortcuts.stop()
        ac_free(engine)
        engine = nil
    }

    private func updateControls() {
        restItem.title = (paused || parked ? "Resume following" : "Rest here") + shortcuts.label(.rest)
        pauseItem.title = paused ? "Show pet" : "Pause and hide"
        let state = paused ? "Hidden" : parked ? "Resting · Drag to move" : "Following"
        if let panel {
            let ignore = !parked || paused
            if ignore { dragSurface.cancelDrag() }
            panel.ignoresMouseEvents = ignore
            panel.invalidateCursorRects(for: dragSurface)
        }
        menuItem.button?.toolTip = "AnimalCursor Native · " + pets[active].1 + " · " + state
        menuItem.button?.image = NSImage(systemSymbolName: parked && !paused ? "moon.zzz.fill" : "pawprint.fill",
                                        accessibilityDescription: menuItem.button?.toolTip)
    }

    @objc private func selectSize(_ item: NSMenuItem) {
        guard sizeOptions.contains(item.tag) else { return }
        for choice in sizeMenu.items { choice.state = choice == item ? .on : .off }
        if !testing { UserDefaults.standard.set(item.tag, forKey: "animalSizePercent") }
        motion.scale = Double(item.tag) / 100
        if parked, let screen = panel.screen {
            motion.moveRestingPet(to: motion.center, in: screen.visibleFrame)
        }
        // Resize the overlay and drag surface together. The Metal target stays
        // at its original resolution, independent of the logical display size.
        let side = motion.panelSide
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        panel.setFrame(NSRect(x: (motion.center.x - side / 2).rounded(),
                              y: (motion.center.y - side / 2).rounded(),
                              width: side, height: side), display: false)
        layer.contentsScale = 320 / side
        layer.drawableSize = CGSize(width: 320, height: 320)
        CATransaction.commit()
        panel.invalidateCursorRects(for: dragSurface)
        lastFrame = -.infinity
        if !paused { tick() }
    }

    @objc private func openSprites() {
        if let url = Bundle.main.url(forResource: "sprites", withExtension: "html") {
            NSWorkspace.shared.open(url)
        }
    }

    @objc private func playClip(_ item: NSMenuItem) {
        guard let key = item.representedObject as? String else { return }
        if paused { togglePause(pauseItem) }
        play(key, at: ProcessInfo.processInfo.systemUptime - start)
    }

    private func play(_ key: String, at now: Double) {
        serial += 1
        action = key
        // Allow two display ticks for the clock to start the clip. The menu
        // previews two walking strides or four running strides.
        let cycles = key == "walk" ? 2.0 : key == "run" ? 4.0 : 1.0
        let duration = clipDurations[key].map { $0 * cycles } ?? 3.1
        animateUntil = now + duration + 2.0 / 60
        lastFrame = -.infinity
        if !paused && (slowClock || timer?.isValid != true) { startClock() }
    }

    private func gestures(_ mouse: CGPoint, at now: Double) {
        if shake.sample(mouse, at: now) { play("roll", at: now) }
    }

    @objc private func toggleRest() {
        if paused {
            parked = false
            togglePause(pauseItem)
            return
        }
        parked.toggle()
        shake = HorizontalShake()
        action = ""
        animateUntil = 0
        if !paused && (slowClock || timer?.isValid != true) { startClock() }
        lastFrame = -.infinity
        updateControls()
        tick()
    }

    @objc private func showPicker() {
        if picker == nil {
            let popup = PetPicker(catalog: pets)
            popup.onPick = { [weak self] index in
                guard let self else { return }
                self.selectPet(self.petItems[index])
            }
            popup.onClose = { [weak self] in
                self?.shake = HorizontalShake()
                self?.lastFrame = -.infinity
            }
            picker = popup
        }
        picker?.present(current: active, near: NSEvent.mouseLocation)
    }

    @objc private func nextPet() {
        selectPet(petItems[(active + 1) % pets.count])
    }

    private func graphicsError() {
        timer?.invalidate()
        panel.orderOut(nil)
        if CommandLine.arguments.contains("--smoke-test") { exit(22) }
        let alert = NSAlert()
        alert.messageText = "AnimalCursor couldn't draw the pet"
        alert.informativeText = "Metal could not start or the graphics device was lost. Please reopen AnimalCursor."
        alert.runModal()
        NSApp.terminate(nil)
    }

    // A running legacy preview can own both global shortcuts during side-by-side tests.
    private func simulateShortcut(_ key: PetShortcut) -> Bool {
        if shortcuts.label(key).contains("unavailable") {
            print("Shortcut already occupied, checking the menu action instead")
            switch key {
            case .rest: toggleRest()
            case .next: nextPet()
            case .picker: showPicker()
            }
            return true
        }
        return shortcuts.test(key)
    }

    // Deliver AppKit events directly to this panel, without moving the system pointer.
    private func checkDrag() {
        guard let screen = panel.screen else { exit(11) }
        let start = CGPoint(x: panel.frame.midX, y: panel.frame.midY)
        let dx: CGFloat = start.x < screen.visibleFrame.midX ? 105 : -105
        let dy: CGFloat = start.y < screen.visibleFrame.midY ? 74 : -74
        let grip = CGPoint(x: start.x + 9, y: start.y - 11)
        func send(_ type: NSEvent.EventType, _ x: CGFloat, _ y: CGFloat) {
            let point = panel.convertPoint(fromScreen: CGPoint(x: grip.x + x, y: grip.y + y))
            guard let event = NSEvent.mouseEvent(with: type, location: point, modifierFlags: [],
                    timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: panel.windowNumber,
                    context: nil, eventNumber: 0, clickCount: 1, pressure: 1) else { exit(12) }
            panel.sendEvent(event)
        }
        send(.leftMouseDown, 0, 0)
        send(.leftMouseDragged, dx / 2, dy / 2)
        send(.leftMouseDragged, dx, dy)
        send(.leftMouseUp, dx, dy)
        tick()
        guard motion.center == CGPoint(x: start.x + dx, y: start.y + dy),
              panel.frame.midX == motion.center.x, panel.frame.midY == motion.center.y,
              parked, motion.sleeping else { exit(13) }
        print("Passed off-centre mouse grab, drag, release and parked position checks")
    }

    // Local test runs against our own window only. No mouse injection or screen capture.
    private func checkPreview() {
        guard panel.ignoresMouseEvents, panel.isVisible, !panel.isOpaque,
              panel.backgroundColor.alphaComponent == 0, !layer.isOpaque, layer.device != nil, layer.drawableSize == CGSize(width: 320, height: 320),
              let lastPet = petItems.last, timer?.isValid == true else { exit(3) }
        guard simulateShortcut(.rest), parked, motion.sleeping, panel.isVisible,
              !panel.ignoresMouseEvents, restItem.title.hasPrefix("Resume following") else { exit(8) }
        checkDrag()
        let original = motion.center
        for value in sizeOptions + [100] {
            guard let item = sizeMenu.item(withTag: value) else { exit(33) }
            sizeMenu.performActionForItem(at: sizeMenu.index(of: item))
            let side = CGFloat(128 * value) / 100
            let expected = CGSize(width: side, height: side)
            guard panel.frame.size == expected, dragSurface.bounds.size == expected,
                  layer.bounds.size == expected, layer.drawableSize == CGSize(width: 320, height: 320),
                  item.state == .on, sizeMenu.items.filter({ $0.state == .on }).count == 1,
                  parked, !panel.ignoresMouseEvents, motion.center == original else { exit(34) }
            if value == 200 { checkDrag() }
            if motion.center != original {
                motion.moveRestingPet(to: original, in: panel.screen!.visibleFrame)
                positionPanel()
            }
        }
        print("Passed size presets, Metal resolution, parked center and enlarged drag checks")
        guard pets.count == 15, simulateShortcut(.picker), let picker, picker.isVisible, picker.hasPortraits else { exit(23) }
        let anchor = motion.center
        DispatchQueue.main.asyncAfter(deadline: .now()+0.5) {
            self.checkPicker(anchor: anchor, lastPet: lastPet)
        }
    }

    private func checkPicker(anchor: CGPoint, lastPet: NSMenuItem) {
        guard let picker, picker.isVisible else { exit(30) }
        let locked = (CGSessionCopyCurrentDictionary() as? [String:Any])?["CGSSessionScreenIsLocked"] as? Bool == true
        if locked {
            print("Screen locked. Live focus check skipped. Testing picker events directly.")
        } else if !picker.isKeyWindow { print("Picker did not receive keyboard focus"); exit(30) }
        func key(_ code: UInt16, _ text: String) {
            guard let event = NSEvent.keyEvent(with: .keyDown, location: .zero,
                modifierFlags: [], timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: picker.windowNumber,
                context: nil, characters: text, charactersIgnoringModifiers: text, isARepeat: false, keyCode: code) else { exit(24) }
            if locked { picker.sendEvent(event) } else { NSApp.sendEvent(event) }
        }
        if let path = ProcessInfo.processInfo.environment["ANIMAL_PICKER_SNAPSHOT"], let view = picker.contentView,
           let bitmap = view.bitmapImageRepForCachingDisplay(in: view.bounds) {
            view.cacheDisplay(in: view.bounds, to: bitmap)
            try? bitmap.representation(using: .png, properties: [:])?.write(to: URL(fileURLWithPath: path))
        }
        key(46, "m")
        key(31, "o")
        key(45, "n")
        key(36, "\r")
        guard !picker.isVisible, pets[active].0 == "monkey", motion.center == anchor, parked else { exit(32) }
        showPicker()
        key(31, "o")
        key(8, "c")
        key(17, "t")
        key(36, "\r")
        guard !picker.isVisible, pets[active].0 == "octopus", motion.center == anchor, parked else { exit(25) }
        showPicker()
        key(124, "")
        key(53, "")
        guard !picker.isVisible, pets[active].0 == "octopus" else { exit(26) }
        showPicker()
        key(124, "")
        key(36, "\r")
        guard pets[active].0 == "greensnake" else { exit(27) }
        showPicker()
        guard let button = picker.contentView?.subviews.compactMap({ $0 as? NSButton }).first(where: { $0.title == "Ladybug" }) else { exit(28) }
        button.performClick(nil)
        guard pets[active].0 == "ladybug", parked, motion.center == anchor, !picker.isVisible else { exit(29) }
        selectPet(petItems[0])
        print("Passed picker portrait, search, arrows, return, escape and preserved rest position tests")
        for i in 1...pets.count {
            guard simulateShortcut(.next), active == i % pets.count,
                  petItems[active].state == .on, parked, motion.center == anchor else { exit(9) }
        }
        guard simulateShortcut(.rest), !parked, !motion.sleeping, panel.ignoresMouseEvents else { exit(10) }
        print("Passed visible rest, cycling and resume checks")
        guard let larger = sizeMenu.item(withTag: 150) else { exit(35) }
        selectSize(larger)
        guard panel.ignoresMouseEvents, panel.frame.width == 192 else { exit(36) }
        togglePause(pauseItem)
        guard !panel.isVisible, timer?.isValid == false else { exit(4) }
        selectPet(lastPet)
        togglePause(pauseItem)
        guard panel.isVisible, lastPet.state == .on, active == pets.count - 1 else { exit(5) }
        guard motion.scale == 1.5, panel.frame.width == 192 else { exit(37) }
        for i in pets.indices {
            selectPet(petItems[i])
            tick()
        }
        print("Passed Metal layer, hide/resume and full roster drawing checks")
        checkAnimationMenu()
    }

    private func checkAnimationMenu() {
        guard let items = menuItem.menu?.item(withTitle: "Animations")?.submenu?.items,
              items.count == 21, let spin = items.first(where: { $0.title == "Spin" }),
              Bundle.main.url(forResource: "sprites", withExtension: "html") != nil else { exit(14) }
        guard clipDurations.count == items.count else { exit(19) }
        let now = ProcessInfo.processInfo.systemUptime - start
        shake = HorizontalShake()
        for (i, x) in [0, 60, -60, 60, -60].enumerated() {
            gestures(CGPoint(x: x, y: 0), at: now - Double(4-i) * 0.09)
        }
        guard action == "roll", (1.15...1.23).contains(animateUntil - now) else { exit(20) }
        print("Passed shake-to-roll routing and clip timing checks")
        toggleRest()
        DispatchQueue.main.asyncAfter(deadline: .now()+2.1) {
            guard self.parked, self.localNap, self.slowClock, self.timer?.isValid == true else { exit(15) }
            self.playClip(spin)
            DispatchQueue.main.asyncAfter(deadline: .now()+0.35) {
                guard self.parked, !self.localNap, self.action == "spin", self.timer?.isValid == true else { exit(17) }
                DispatchQueue.main.asyncAfter(deadline: .now()+1.05) {
                    guard self.localNap, self.slowClock else { exit(21) }
                    print("Passed animation clock recovery, parked nap and sprite sheet checks")
                    NSApp.terminate(nil)
                }
            }
        }
    }

    @objc private func selectPet(_ item: NSMenuItem) {
        petItems[active].state = .off
        active = item.tag
        localNap = false
        if !paused && timer?.isValid != true { startClock() }
        item.state = .on
        lastFrame = -.infinity
        updateControls()
    }

    @objc private func togglePause(_ item: NSMenuItem) {
        paused.toggle()
        shake = HorizontalShake()
        updateControls()
        if paused {
            timer?.invalidate()
            localNap = false
            panel.orderOut(nil)
        } else {
            follow()
        }
    }

    private func follow() {
        timer?.invalidate()
        if !parked {
            let scale = motion.scale
            motion = Motion()
            motion.scale = scale
        }
        lastFrame = -.infinity
        localNap = false
        startClock()
        tick()
        panel.orderFrontRegardless()
    }

    private func startClock(slow: Bool = false) {
        timer?.invalidate()
        slowClock = slow
        let clock = Timer(timeInterval: slow ? 0.10 : 1.0 / 60, target: self, selector: #selector(tick),
                          userInfo: nil, repeats: true)
        RunLoop.main.add(clock, forMode: .common)
        timer = clock
    }

    private func positionPanel() {
        let origin = CGPoint(x: (motion.center.x - motion.panelSide / 2).rounded(),
                             y: (motion.center.y - motion.panelSide / 2).rounded())
        if origin != panel.frame.origin { panel.setFrameOrigin(origin) }
    }

    @objc private func tick() {
        guard !paused, picker?.isVisible != true else { return }
        let now = ProcessInfo.processInfo.systemUptime - start
        if parked && slowClock && localNap {
            sendFrame(at: now, playing: false)
            return
        }
        if parked {
            motion.settle(at: now)
        } else {
            let mouse = NSEvent.mouseLocation
            if screenRects.isEmpty { screenRects = NSScreen.screens.map { ($0.frame, $0.visibleFrame) } }
            guard let frame = screenRects.first(where: { $0.bounds.contains(mouse) })?.visible ?? screenRects.first?.visible else { return }
            gestures(mouse, at: now)
            motion.step(at: now, pointer: mouse, pressed: NSEvent.pressedMouseButtons != 0, frame: frame)
        }
        positionPanel()

        let turning = abs(motion.heading - lastYaw) > 0.008
        let settling = motion.rest > 0.015 && motion.rest < 0.985
        let idle = motion.run < 0.015 && motion.tap == 0 && !turning && !settling
        let playing = now < animateUntil
        let settled = motion.sleeping && idle && !playing && motion.rest > 0.995
        if slowClock != (settled && parked) { startClock(slow: settled && parked) }
        guard !idle || playing || localNap != settled || now - lastFrame >= (motion.sleeping ? 0.10 : 0.05) else { return }
        localNap = settled
        lastYaw = motion.heading
        sendFrame(at: now, playing: playing)
    }

    private func sendFrame(at now: Double, playing: Bool) {
        var frame = AnimalFrame(t: now, run: motion.run, phase: motion.phase,
                                heading: motion.heading, rest: motion.rest, look: motion.look,
                                gaze: motion.gaze, tap: motion.tap, serial: UInt64(serial),
                                pet: Int32(active), action: playing ? (clips[action] ?? -1) : -1,
                                sleeping: motion.sleeping)
        lastFrame = now
        if !ac_draw(engine, &frame) { graphicsError() }
    }
}

let app = NSApplication.shared
let companion = Companion()
app.delegate = companion
app.setActivationPolicy(.accessory)
app.run()
