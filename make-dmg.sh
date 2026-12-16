#!/bin/sh
# Builds target/dmg/Amazeing-<version>.dmg on macOS.
# The icon is drawn from contrib/image/icon.svg with rsvg-convert (brew install librsvg);
# set $ICON to a 1024x1024 PNG to use that instead.
set -eu

cd "$(dirname "$0")"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
out=target/dmg
app="$out/root/Amazeing.app"

cargo build --release --target-dir target

rm -rf "$out"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$out/amazeing.iconset"

icon=${ICON:-$out/icon_1024.png}
if [ -z "${ICON:-}" ]; then
    if ! command -v rsvg-convert >/dev/null; then
        echo "rsvg-convert not found: install librsvg, or set ICON to a 1024x1024 PNG" >&2
        exit 1
    fi
    rsvg-convert -w 1024 -h 1024 contrib/image/icon.svg -o "$icon"
elif [ ! -f "$icon" ]; then
    echo "icon not found: $icon (a 1024x1024 PNG is needed)" >&2
    exit 1
fi
cp target/release/amazeing "$app/Contents/MacOS/"

for size in 16 32 128 256 512; do
    sips -z $size $size "$icon" --out "$out/amazeing.iconset/icon_${size}x${size}.png" >/dev/null
    double=$((size * 2))
    sips -z $double $double "$icon" --out "$out/amazeing.iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$out/amazeing.iconset" -o "$app/Contents/Resources/amazeing.icns"

cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Amazeing</string>
  <key>CFBundleIdentifier</key><string>io.github.eendroroy.amazeing</string>
  <key>CFBundleExecutable</key><string>amazeing</string>
  <key>CFBundleIconFile</key><string>amazeing</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST

codesign --force --sign - "$app"
ln -s /Applications "$out/root/Applications"
dmg="$out/Amazeing-$version.dmg"
rm -f "$dmg"
# `diskutil image` replaces `hdiutil create` from macOS 26; older systems only have the latter.
if diskutil image create from -h >/dev/null 2>&1; then
  diskutil image create from --format UDZO --volumeName Amazeing "$out/root" "$dmg"
else
  hdiutil create -volname Amazeing -srcfolder "$out/root" -format UDZO "$dmg"
fi
