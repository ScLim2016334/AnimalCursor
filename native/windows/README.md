# AnimalCursor for Windows x64

This is an unsigned desktop preview. Target Windows 10 (version 1803 or newer) or Windows 11 on a PC with a compatible wgpu graphics driver. It does not install a service, change the system cursor, or add a startup item. The Windows runtime and power draw require live validation on Windows.

## Play and feeding

Open the paw or moon in the Mac menu bar, or the pet in the Windows tray.

- **Rest here** or **Control + Shift + P** keeps your pet in place. Drag it to move it. Press **Control + Shift + P** again or choose **Follow cursor** to walk back to the pointer.
- **Self-play** lets the pet wander along the bottom of the current display and pick from 13 actions. Switch to **Follow cursor** to call it back.
- **Feeding** drops a treat when the pointer stays still for about 0.3 seconds. Move away and the pet will chase the treat. After it eats, move the pointer at least 48 screen points and pause again. Each animal has a different treat.
- **Preview animal call** plays the selected pet's sound once at your current volume. It works even when automatic calls are off.
- **Animal calls on volume change** plays a short animal-specific sound when the system output level changes. Raising the volume plays the full call. Lowering it plays a softer variation. A held key lets the current sound finish. It starts enabled. Use the menu to turn it off. The app remembers your choice. Muted or fixed-volume outputs may stay silent.

## Use the preview

Extract the folder and launch **AnimalCursor.exe**. Click the animal icon in the notification area, including the hidden icons menu, for all controls.

- In the tray menu, choose **Animal size** to switch between 50%, 75%, 100%, 125%, 150% and 200%. Your choice applies to all animals and is saved locally. Pick **100% (Default)** to reset.
- **Ctrl + Shift + M** opens the animal picker at the pointer. Click a portrait or use the arrow keys and Enter. Escape closes the picker without changing the pet. A check mark shows which pet is active.
- **Ctrl + Shift + P** parks the pet. Drag the resting pet to move it. Switching animals keeps the resting spot. Use the shortcut again to resume tracking.
- **Ctrl + Shift + N** cycles animals. The tray menu includes **Choose an animal** and 21 animation previews. If another app owns a shortcut, use the tray menu instead.
- Shake horizontally to roll, circle the cursor to turn, or click for a paw swat. Five seconds of inactivity lets the pet nap.
- **Pause and hide** suspends cursor polling and rendering. **Show pet** brings it back. **Quit AnimalCursor** closes the app.
- **Open sprite sheet** is optional. It opens the bundled inspector for the original six animals in your default browser. The running pet uses the Rust renderer and does not load those HTML or JavaScript files.

## Build and validate from source

Use a Windows machine with Rust stable for x86_64-pc-windows-msvc, Visual Studio C++ Build Tools, and the Windows SDK. In the project root, run the following in PowerShell.

```powershell
.\native\windows\build.ps1 -SmokeTest
```

The script creates a new preview folder and ZIP under `native\target`. The optional smoke test submits every pet to the GPU, checks premultiplied transparency, creates tray icons, verifies the picker command IDs, portraits and check mark, updates a hidden layered window and verifies parking and click-through styles. It leaves the pointer alone. An existing extracted preview can run the same checks from its folder in PowerShell.

```powershell
$test = Start-Process -FilePath '.\AnimalCursor.exe' -ArgumentList '--smoke-test' -Wait -PassThru
$test.ExitCode  # 0 on success
```

Before distribution, test actual overlay behavior and resource use on integrated and discrete GPUs. Check click-through over other apps, mixed-DPI monitor transitions and dragging, taskbar restart, pause and resume, global shortcut conflicts, gestures and every menu animation. Include a game and a battery-powered session. The Windows path reads a 320 × 320 premultiplied frame back from wgpu, filters to 128 logical points at the monitor's DPI, and passes it to UpdateLayeredWindow. Its costs can differ from the Metal presentation path on macOS.
