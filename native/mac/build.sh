#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
if [ -x .tools/cargo/bin/cargo ]; then
    export CARGO_HOME="$PWD/.tools/cargo" RUSTUP_HOME="$PWD/.tools/rustup"
    export PATH="$CARGO_HOME/bin:$PATH"
fi
app="${BUILD_DIR:-build/v084}/AnimalCursor Native.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
work=target/mac-slices
mkdir -p "$work"
build_slice() {
    arch="$1"
    case "$arch" in
        arm64) triple=aarch64-apple-darwin ;;
        x86_64) triple=x86_64-apple-darwin ;;
        *) echo "Unsupported Mac architecture $arch" >&2; exit 1 ;;
    esac
    if [ "$arch" = "$(uname -m)" ]; then
        cargo build --locked --release --lib
        lib=target/release/libanimalcursor.a
    else
        cargo build --locked --release --target "$triple" --lib
        lib="target/$triple/release/libanimalcursor.a"
    fi
    xcrun swiftc -D NATIVE_PICKER -swift-version 6 -O -target "$arch-apple-macos12.0" \
        -module-cache-path "${TMPDIR:-/tmp}/AnimalCursor-SwiftModules" \
        -import-objc-header mac/Renderer.h "${MAC_ENTRY:-mac/main.swift}" mac/Picker.swift mac/VolumeCalls.swift ../mac/Motion.swift ../mac/Shortcuts.swift \
        "$lib" -framework Metal -framework QuartzCore -framework CoreGraphics \
        -framework Foundation -framework IOKit -framework Security -o "$work/$arch"
}
exe="$app/Contents/MacOS/AnimalCursorNative"
if [ "${1:-}" = "--universal" ]; then
    build_slice arm64
    build_slice x86_64
    xcrun lipo -create "$work/arm64" "$work/x86_64" -output "$exe"
else
    build_slice "$(uname -m)"
    cp "$work/$(uname -m)" "$exe"
fi
cp mac/Info.plist "$app/Contents/"
cp ../LICENSE.md "$app/Contents/Resources/"
# Optional, local sprite inspector opens only on an explicit request in the menu.
cp ../pets.js ../flat.js ../sprites.html ../index.html ../meadow.js "$app/Contents/Resources/"
mkdir -p "$app/Contents/Resources/portraits"
cp mac/portraits/*.png "$app/Contents/Resources/portraits/"
codesign --force --sign - "$app"
codesign --verify --strict --all-architectures "$app"
(cd "$app" && pwd)
