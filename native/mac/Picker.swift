import AppKit
import Carbon.HIToolbox

// Temporarily give the picker keyboard focus, then return to the previous
// app on selection or Escape. The desktop pet never becomes a key window.
@MainActor
private final class PetTile: NSButton {
    var portrait: NSImage?
    var picked = false
    var focused = false
    var pointerEntered: (() -> Void)?
    private var tracking: NSTrackingArea?

    override func updateTrackingAreas() {
        super.updateTrackingAreas()
        if let tracking { removeTrackingArea(tracking) }
        tracking = NSTrackingArea(rect: bounds, options: [.activeAlways, .mouseEnteredAndExited, .inVisibleRect],
                                  owner: self, userInfo: nil)
        addTrackingArea(tracking!)
    }
    override func mouseEntered(with event: NSEvent) { pointerEntered?() }
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }
    override func resetCursorRects() { addCursorRect(bounds, cursor: .pointingHand) }
    override func draw(_ dirtyRect: NSRect) {
        let accent = NSColor(srgbRed: 0.075, green: 0.425, blue: 0.37, alpha: 1)
        let tile = NSBezierPath(roundedRect: bounds.insetBy(dx: 1.5, dy: 1.5), xRadius: 15, yRadius: 15)
        let fill: NSColor = picked ? NSColor(srgbRed: 0.84, green: 0.95, blue: 0.89, alpha: 1)
            : focused ? NSColor(srgbRed: 0.92, green: 0.96, blue: 0.93, alpha: 1) : .clear
        fill.setFill()
        tile.fill()
        if focused {
            accent.setStroke()
            tile.lineWidth = 2
            tile.stroke()
        }
        NSGraphicsContext.current?.imageInterpolation = .high
        let size: CGFloat = isHighlighted ? 91 : 98
        let pos = NSRect(x: bounds.midX - size / 2, y: 37 - size / 2, width: size, height: size)
        portrait?.draw(in: pos, from: .zero, operation: .sourceOver, fraction: 1,
                       respectFlipped: true, hints: nil)
        let text = NSAttributedString(string: title, attributes: [
            .font: NSFont.systemFont(ofSize: 12.5, weight: .semibold),
            .foregroundColor: picked ? accent : NSColor(srgbRed: 0.20, green: 0.22, blue: 0.24, alpha: 1)])
        text.draw(at: NSPoint(x: (bounds.width - text.size().width)/2, y: 75))
        if picked {
            let badge = NSRect(x: bounds.width - 23, y: 7, width: 16, height: 16)
            accent.setFill()
            NSBezierPath(ovalIn: badge).fill()
            let tick = NSBezierPath()
            tick.move(to: NSPoint(x: badge.minX+4, y: 15))
            tick.line(to: NSPoint(x: badge.minX+7, y: 18))
            tick.line(to: NSPoint(x: badge.minX+12, y: 12))
            tick.lineCapStyle = .round
            tick.lineJoinStyle = .round
            tick.lineWidth = 1.8
            NSColor.white.setStroke()
            tick.stroke()
        }
    }
}

@MainActor
final class PetPicker: NSPanel {
    private let catalog: [(String,String)]
    private var tiles: [PetTile] = []
    private var matches: [Int] = []
    private var focus = 0
    private var current = 0
    private var query = ""
    private let columns = 5
    private let titleLabel = NSTextField(labelWithString: "Choose an animal")
    private let summary = NSTextField(labelWithString: "")
    private let help = NSTextField(labelWithString: "")
    private let empty = NSTextField(labelWithString: "No matches. Press Delete to edit your search.")
    private var previousApp: NSRunningApplication?
    private var outside: Any?
    private var local: Any?
    var onPick: ((Int) -> Void)?
    var onClose: (() -> Void)?
    override var canBecomeKey: Bool { true }
    override var canBecomeMain: Bool { false }

    init(catalog: [(String,String)]) {
        self.catalog = catalog
        super.init(contentRect: NSRect(x: 0,y: 0,width: 554,height: 390),
                   styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
        isReleasedWhenClosed = false
        isOpaque = false
        backgroundColor = .clear
        hasShadow = true
        level = .popUpMenu
        becomesKeyOnlyIfNeeded = false
        hidesOnDeactivate = false
        collectionBehavior = [.canJoinAllSpaces,.fullScreenAuxiliary,.ignoresCycle,.transient]
        appearance = NSAppearance(named: .aqua)
        let base = contentView!
        base.wantsLayer = true
        base.layer?.cornerRadius = 21
        base.layer?.masksToBounds = true
        base.layer?.backgroundColor = NSColor(srgbRed: 1,green: 0.986,blue: 0.958,alpha: 1).cgColor
        titleLabel.font = .systemFont(ofSize: 19, weight: .bold)
        titleLabel.textColor = NSColor(srgbRed: 0.13,green: 0.22,blue: 0.21,alpha: 1)
        summary.font = .systemFont(ofSize: 13, weight: .medium)
        summary.alignment = .right
        summary.textColor = NSColor(srgbRed: 0.08,green: 0.39,blue: 0.34,alpha: 1)
        help.font = .systemFont(ofSize: 12)
        help.textColor = .darkGray
        help.alignment = .center
        empty.alignment = .center
        for label in [titleLabel,summary,help,empty] { base.addSubview(label) }
        let close = NSButton(image: NSImage(systemSymbolName: "xmark.circle.fill",
            accessibilityDescription: "Close picker")!, target: self, action: #selector(dismissPicker))
        close.isBordered = false
        close.contentTintColor = .gray
        close.frame = NSRect(x: 508, y: 350, width: 26, height: 26)
        close.imageScaling = .scaleProportionallyUpOrDown
        base.addSubview(close)
        titleLabel.frame = NSRect(x: 24, y: 350, width: 220, height: 26)
        summary.frame = NSRect(x: 245,y: 352,width: 254,height: 20)
        help.frame = NSRect(x: 12,y: 12,width: 530,height: 18)
        empty.frame = NSRect(x: 8,y: 207,width: 538,height: 24)
        for (i,pet) in catalog.enumerated() {
            let tile = PetTile(frame: .zero)
            tile.title = pet.1
            tile.setAccessibilityLabel(pet.1)
            tile.tag = i
            tile.isBordered = false
            tile.focusRingType = .none
            tile.target = self
            tile.action = #selector(selectTile(_:))
            tile.pointerEntered = { [weak self] in self?.highlight(i) }
            if let url = Bundle.main.url(forResource: pet.0, withExtension: "png", subdirectory: "portraits") {
                tile.portrait = NSImage(contentsOf: url)
            }
            base.addSubview(tile)
            tiles.append(tile)
        }
    }
    var hasPortraits: Bool { tiles.allSatisfy { $0.portrait != nil } }

    private func highlight(_ index: Int) {
        guard matches.contains(index), index != focus else { return }
        tiles[focus].focused = false
        tiles[focus].needsDisplay = true
        focus = index
        tiles[index].focused = true
        tiles[index].needsDisplay = true
    }
    private func filter() {
        matches = catalog.indices.filter { query.isEmpty || catalog[$0].1.localizedCaseInsensitiveContains(query) }
        focus = query.isEmpty ? current : matches.first ?? current
        summary.stringValue = query.isEmpty ? "\(catalog.count) animals" : "Search  “\(query)”"
        help.stringValue = "Type to search     ·     Arrows to navigate     ·     Return to choose     ·     Esc to close"
        empty.isHidden = !matches.isEmpty
        for (i,tile) in tiles.enumerated() {
            guard let j = matches.firstIndex(of: i) else { tile.isHidden = true; continue }
            tile.isHidden = false
            let row = j / columns
            let count = min(columns, matches.count-row*columns)
            let inset = CGFloat(columns-count)*52
            tile.frame = NSRect(x: 17 + inset + CGFloat(j%columns)*104,
                                y: 241 - CGFloat(row)*101,width: 104,height: 98)
            tile.picked = i == current
            tile.focused = i == focus
            tile.needsDisplay = true
        }
    }
    func present(current: Int, near point: CGPoint) {
        if isVisible { dismissPicker(); return }
        self.current = current
        query = ""
        filter()
        guard let screen = NSScreen.screens.first(where: { $0.frame.contains(point) }) ?? NSScreen.main else { return }
        let visible = screen.visibleFrame.insetBy(dx: 6,dy: 6)
        let x = min(max(point.x - frame.width/2, visible.minX),visible.maxX-frame.width)
        let y = min(max(point.y - frame.height + 26, visible.minY),visible.maxY-frame.height)
        setFrameOrigin(NSPoint(x: x.rounded(),y: y.rounded()))
        if let front = NSWorkspace.shared.frontmostApplication,
           front.processIdentifier != ProcessInfo.processInfo.processIdentifier {
            previousApp = front
        }
        makeKeyAndOrderFront(nil)
        DispatchQueue.main.async { [weak self] in
            guard let self, self.isVisible, !self.isKeyWindow else { return }
            NSRunningApplication.current.activate(options: [.activateIgnoringOtherApps])
            self.makeKeyAndOrderFront(nil)
        }
        let clicks: NSEvent.EventTypeMask = [.leftMouseDown,.rightMouseDown,.otherMouseDown]
        outside = NSEvent.addGlobalMonitorForEvents(matching: clicks) { [weak self] _ in
            MainActor.assumeIsolated { self?.dismissPicker() }
        }
        local = NSEvent.addLocalMonitorForEvents(matching: clicks) { [weak self] event in
            MainActor.assumeIsolated {
                if event.window !== self { self?.dismissPicker() }
            }
            return event
        }
    }
    @objc func dismissPicker() {
        guard isVisible else { return }
        if let outside {
            NSEvent.removeMonitor(outside)
            self.outside = nil
        }
        if let local {
            NSEvent.removeMonitor(local)
            self.local = nil
        }
        let restore = isKeyWindow && NSApp.isActive
        orderOut(nil)
        if restore { previousApp?.activate(options: []) }
        previousApp = nil
        onClose?()
    }
    override func resignKey() {
        super.resignKey()
        if outside != nil { dismissPicker() }
    }
    @objc private func selectTile(_ tile: NSButton) {
        dismissPicker()
        onPick?(tile.tag)
    }
    override func sendEvent(_ event: NSEvent) {
        guard event.type == .keyDown, event.modifierFlags.intersection([.command,.control,.option]).isEmpty
        else { super.sendEvent(event); return }
        let i = matches.firstIndex(of:focus) ?? 0
        let last = matches.count - 1
        switch Int(event.keyCode) {
        case kVK_Escape: dismissPicker()
        case kVK_Return, kVK_ANSI_KeypadEnter:
            if !matches.isEmpty { selectTile(tiles[focus]) }
        case kVK_Delete, kVK_ForwardDelete:
            if !query.isEmpty { query.removeLast(); filter() }
        case kVK_LeftArrow, kVK_RightArrow, kVK_UpArrow, kVK_DownArrow, kVK_Tab:
            guard last >= 0 else { return }
            let j: Int
            switch Int(event.keyCode) {
            case kVK_UpArrow: j = max(0,i-columns)
            case kVK_DownArrow: j = min(last,i+columns)
            case kVK_LeftArrow: j = i == 0 ? last : i-1
            default: j = i == last ? 0 : i+1
            }
            highlight(matches[j])
        default:
            if let text = event.characters, query.count < 20, text.allSatisfy({ $0.isLetter || $0 == " " }) {
                query.append(text)
                filter()
            }
        }
    }
}
