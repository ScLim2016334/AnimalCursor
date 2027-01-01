import AppKit
import CoreAudio
import AudioToolbox

/// Listen to output changes without intercepting media keys or opening the mic.
@MainActor final class VolumeCalls {
    private let system = AudioObjectID(kAudioObjectSystemObject)
    private var device = AudioObjectID(kAudioObjectUnknown)
    private var route = AudioObjectPropertyAddress(mSelector: kAudioHardwarePropertyDefaultOutputDevice,
        mScope: kAudioObjectPropertyScopeGlobal, mElement: 0)
    private var volume = AudioObjectPropertyAddress(mSelector: kAudioHardwareServiceDeviceProperty_VirtualMainVolume,
        mScope: kAudioDevicePropertyScopeOutput, mElement: 0)
    private var previous: Float?
    private var sound: NSSound?
    var pet: (() -> Int?)?
    private lazy var routeChanged: AudioObjectPropertyListenerBlock = { @Sendable [weak self] _, _ in
        MainActor.assumeIsolated { self?.attach() }
    }
    private lazy var changed: AudioObjectPropertyListenerBlock = { @Sendable [weak self] _, _ in
        MainActor.assumeIsolated { self?.sample() }
    }

    func start() {
        AudioObjectAddPropertyListenerBlock(system, &route, .main, routeChanged)
        attach()
    }
    func stop() {
        silence()
        AudioObjectRemovePropertyListenerBlock(system, &route, .main, routeChanged)
        detach()
    }
    func silence() { sound?.stop(); sound = nil }
    private func detach() {
        if device != 0 { AudioObjectRemovePropertyListenerBlock(device, &volume, .main, changed) }
        device = 0
        previous = nil
    }
    private func attach() {
        detach()
        var id: AudioObjectID = 0
        var size: UInt32 = 4
        guard AudioObjectGetPropertyData(system, &route, 0, nil, &size, &id) == noErr, id != 0 else { return }
        device = id
        volume.mSelector = kAudioHardwareServiceDeviceProperty_VirtualMainVolume
        volume.mElement = 0
        if !AudioObjectHasProperty(id, &volume) {
            volume.mSelector = kAudioDevicePropertyVolumeScalar
            if !AudioObjectHasProperty(id, &volume) { volume.mElement = 1 }
        }
        sample()
        AudioObjectAddPropertyListenerBlock(id, &volume, .main, changed)
    }
    private func sample() {
        var size: UInt32 = 4
        var value: Float = 0
        guard device != 0, AudioObjectGetPropertyData(device, &volume, 0, nil, &size, &value) == noErr else { return }
        let old = previous
        previous = value
        guard let old, abs(old-value) > 0.0001, value > 0, sound?.isPlaying != true,
              let index = pet?() else { return }
        play(index, up: value > old)
    }
    func play(_ index: Int, up: Bool) {
        silence()
        sound = Self.makeSound(index, up: up)
        sound?.play()
    }
    static func makeSound(_ index: Int, up: Bool) -> NSSound? {
        var bytes: UnsafePointer<UInt8>?
        let length = ac_call(Int32(index), up, &bytes)
        guard let bytes, length > 0 else { return nil }
        return NSSound(data: Data(bytes: bytes, count: Int(length)))
    }
}
