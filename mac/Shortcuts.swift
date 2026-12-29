import Carbon.HIToolbox
import AppKit

enum PetShortcut: UInt32, CaseIterable {
    case rest = 1, next
    #if NATIVE_PICKER
    case picker
    #endif
    var code: UInt32 {
        switch self {
        case .rest: UInt32(kVK_ANSI_P)
        case .next: UInt32(kVK_ANSI_N)
        #if NATIVE_PICKER
        case .picker: UInt32(kVK_ANSI_M)
        #endif
        }
    }
    var label: String {
        switch self {
        case .rest: "⌃⇧P"
        case .next: "⌃⇧N"
        #if NATIVE_PICKER
        case .picker: "⌃⇧M"
        #endif
        }
    }
    var hotKeyID: EventHotKeyID { EventHotKeyID(signature: 0x41504333, id: rawValue) }
}

// Register only these combinations for this app's lifetime. No global event monitor.
@MainActor
final class Shortcuts {
    private var handler: EventHandlerRef?
    private var keys: [PetShortcut: EventHotKeyRef] = [:]
    private let perform: (PetShortcut) -> Void

    init(perform: @escaping (PetShortcut) -> Void) {
        self.perform = perform
        var type = EventTypeSpec(eventClass: OSType(kEventClassKeyboard), eventKind: UInt32(kEventHotKeyReleased))
        let result = InstallEventHandler(GetApplicationEventTarget(), { _, event, user in
            guard let event, let user else { return OSStatus(eventNotHandledErr) }
            var id = EventHotKeyID()
            let status = GetEventParameter(event, EventParamName(kEventParamDirectObject),
                                           EventParamType(typeEventHotKeyID), nil,
                                           MemoryLayout<EventHotKeyID>.size, nil, &id)
            guard status == noErr, let key = PetShortcut(rawValue: id.id),
                  id.signature == key.hotKeyID.signature else { return OSStatus(eventNotHandledErr) }
            let manager = Unmanaged<Shortcuts>.fromOpaque(user).takeUnretainedValue()
            MainActor.assumeIsolated { manager.perform(key) }
            return noErr
        }, 1, &type, Unmanaged.passUnretained(self).toOpaque(), &handler)
        guard result == noErr else { return }
        for key in PetShortcut.allCases {
            var ref: EventHotKeyRef?
            if RegisterEventHotKey(key.code, UInt32(controlKey | shiftKey), key.hotKeyID,
                                   GetApplicationEventTarget(), 0, &ref) == noErr {
                keys[key] = ref
            }
        }
    }

    func label(_ key: PetShortcut) -> String {
        keys[key] == nil ? "  (shortcut unavailable)" : "    " + key.label
    }

    func stop() {
        for ref in keys.values { UnregisterEventHotKey(ref) }
        keys.removeAll()
        if let handler { RemoveEventHandler(handler) }
        handler = nil
    }

    // Route a private test event to our handler. Never synthesize OS keystrokes.
    func test(_ key: PetShortcut) -> Bool {
        guard keys[key] != nil else { return false }
        var event: EventRef?
        guard CreateEvent(nil, OSType(kEventClassKeyboard), UInt32(kEventHotKeyReleased),
                          GetCurrentEventTime(), 0, &event) == noErr, let event else { return false }
        defer { ReleaseEvent(event) }
        var id = key.hotKeyID
        guard SetEventParameter(event, EventParamName(kEventParamDirectObject), EventParamType(typeEventHotKeyID),
                                MemoryLayout<EventHotKeyID>.size, &id) == noErr else { return false }
        return SendEventToEventTarget(event, GetApplicationEventTarget()) == noErr
    }
}
