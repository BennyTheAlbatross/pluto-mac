#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
out="$PWD/build"
mkdir -p "$out"
p=home/.config/pluto-mac
make -C "$p/hotspot" ODIR="$out/obj" arm64
cp "$out/obj/sketchybar" "$out/sketchybar"
clang -fobjc-arc -O2 "$p/sky.m" -framework Cocoa -o "$out/sky"
clang -fobjc-arc -O2 "$p/carry.m" -framework Cocoa -o "$out/carry"
clang -fobjc-arc -O2 "$p/PlutoStars.m" -framework Cocoa -framework QuartzCore -framework IOKit -o "$out/PlutoStars"
swiftc -O "$p"/wrap-source/*.swift -o "$out/PlutoWrap"
swiftc -O source/omarchy-picker.swift -o "$out/omarchy-picker"
swiftc -O source/quit-app.swift -o "$out/omarchy-quit-app"
for app in planner vpn; do
 cargo build --locked --release --target-dir "$out/rust" --manifest-path "source/$app/Cargo.toml"
 cp "$out/rust/release/omarchy-$app" "$out/"
done
clang -std=c99 -Wall -O2 source/skhd/src/skhd.c -framework Cocoa -framework Carbon -framework CoreServices -o "$out/skhd"
if [[ ! -f "$out/yabai.tar.gz" ]]; then
 curl -fLsS --retry 2 https://github.com/asmvik/yabai/releases/download/v7.1.25/yabai-v7.1.25.tar.gz -o "$out/yabai.tar.gz.part"
 mv "$out/yabai.tar.gz.part" "$out/yabai.tar.gz"
fi
cd "$out"
echo '76f383841570bfe1e3fd24cedd9b1a4b804b43b0f39c86a951c97d187fc6b1b4  yabai.tar.gz' | shasum -a 256 -c -
tar -xOf yabai.tar.gz ./archive/bin/yabai >yabai
echo '372ad557a7c54a6199a78dcbcefe5b60fd0224e5c1f5139cfaed00dfdaa44501  yabai' | shasum -a 256 -c -
chmod 755 yabai
