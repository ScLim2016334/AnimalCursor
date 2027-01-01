# AnimalCursor

A tiny 3D companion for macOS and Windows. Choose one of 15 animals and watch it follow the path of your cursor. Shake the mouse sideways for a roll, draw a circle to turn, or pause for five seconds to let your companion nap.

**Download the 0.8.4 preview** · [macOS Universal](https://github.com/ScLim2016334/AnimalCursor/releases/download/v0.8.4/AnimalCursor-0.8.4-macOS-Universal.zip) · [Windows x64](https://github.com/ScLim2016334/AnimalCursor/releases/download/v0.8.4/AnimalCursor-0.8.4-Windows-x64.zip) · [Release notes and checksums](https://github.com/ScLim2016334/AnimalCursor/releases/tag/v0.8.4)

Quit any older copy first. Extract the ZIP and follow **Start Here.txt**. On Mac, open **AnimalCursor Native.app** and look for the paw in the menu bar. On Windows, keep the extracted folder together and open **AnimalCursor.exe**. The Mac preview is locally signed without Apple notarization. The Windows preview is unsigned and still needs testing on a Windows PC.

[Build from source](#build-from-source) · [Animation gallery](reports/roster-v081.png) · [Noncommercial license](LICENSE.md)

<p align="center">
  <img src="reports/picker-v081.png" width="620" alt="The Mac picker showing all 15 pets, from the red panda to the cobra">
</p>

**New in 0.8.4** · Each of the 15 pets has a full and a softer sound effect. Choose **Preview animal call** from the paw menu on Mac or the pet icon near the clock on Windows. If you see no preview option, quit the older app and launch the newly extracted copy. The 30 AI-generated and edited sound effects are included in the app and play offline.

**Animal size** · Open the Mac menu bar or Windows tray menu and choose **Animal size**. Pick 50%, 75%, 100%, 125%, 150% or 200%. The setting applies to all 15 pets and is saved on this computer. Choose **100% (Default)** to reset.

**Try Monkey** · Press **Control + Shift + M** and choose Monkey. On Mac, type `mon` and press Return.

![Monkey standing, running, waving, napping and facing away](reports/monkey.png)

## Controls

| Action | Shortcut or gesture |
| --- | --- |
| Hear a call | Select **Preview animal call** or change the system output volume |
| Toggle automatic sounds | **Animal calls on volume change** |
| Let the pet wander along the bottom of your screen | **Self-play** |
| Feed the pet | Select **Feeding** and hold your pointer still for 0.3 seconds. Move away while the pet chases the treat. |
| Call your pet back | **Follow cursor**. The pet walks back from its resting spot. |
| Resize your pet | **Animal size** in the app menu |
| Choose a pet | **Control + Shift + M** |
| Switch to the next pet | **Control + Shift + N** |
| Rest or resume following | **Control + Shift + P** |
| Move a resting pet | Drag it to a new spot |
| Roll | Shake the pointer left and right |
| Preview any of the 21 animations | Open **Animations** from the menu bar or system tray |
| Stop updates temporarily | Choose **Pause and hide**, then **Show pet** to resume |

In the picker, click a portrait or use the arrow keys and Return. Escape cancels. On Mac you can type part of a name to filter the grid. If a shortcut is already taken, use the paw in the Mac menu bar or the pet in the Windows system tray.

## Build from source

Start in the repository root with a stable Rust toolchain and Cargo. The desktop renderer uses Rust and wgpu. The Mac overlay uses AppKit and Metal, and the Windows overlay uses Win32. No web server is required.

### macOS

Use Xcode with Swift 6 and the macOS SDK. The app targets macOS 12 or later with Metal. The build script signs the app locally for testing.

```sh
./native/mac/build.sh
open "native/build/v084/AnimalCursor Native.app"
```

For a universal build, install the Rust standard library for both architectures first.

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
./native/mac/build.sh --universal
```

### Windows x64

Use the Rust MSVC toolchain, Visual Studio C++ Build Tools and the Windows SDK. From PowerShell, build the app and run the hidden-window smoke test.

```powershell
.\native\windows\build.ps1 -SmokeTest
```

The script creates a folder and a ZIP under `native/target`. Keep the extracted files together and launch `AnimalCursor.exe`. See the [Windows testing guide](native/windows/README.md). The Windows version has been cross-compiled and still needs testing on a Windows PC.

## Development

The [rigs](native/src/rig.rs), [animation timeline](native/src/animation.rs) and [shaders](native/src/pet.wgsl) are shared across platforms. The optional [sprite inspector](sprites.html) and [browser playground](index.html) run locally in a browser and cover the original six animals. The desktop app includes the full roster.

Run the Rust motion, animation and display scaling tests from the repository root.

```sh
cargo test --manifest-path native/Cargo.toml --locked --release --features desktop-windows
```

To render the roster and regenerate the Mac picker portraits, run the following on a Mac with GPU access. Rebuild the Mac app after regenerating the portraits.

```sh
cd native
cargo run --locked --release --example roster
xcrun swift qa/portraits.swift
```

## License

AnimalCursor is source-available under the [PolyForm Noncommercial License 1.0.0](LICENSE.md). You may use, modify and share the project for noncommercial purposes under those terms. Include the license or its URL when redistributing copies.

For commercial use outside those terms, request a separate license from [ScLim2016334](https://github.com/ScLim2016334). Third-party dependencies retain their own licenses.
