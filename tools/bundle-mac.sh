#!/usr/bin/env bash
# Turns target/release/MrPhotoPrint into "Mr. PhotoPrint.app", a DMG for people and a ZIP for the
# program's own updates (dist/). Run on a Mac after: cargo build --release --locked
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
name="MrPhotoPrint-$version-macos-arm64"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
app="$work/dmg/Mr. PhotoPrint.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$work/icon.iconset" dist
cp target/release/MrPhotoPrint "$app/Contents/MacOS/"
cp LICENSE-MIT LICENSE-APACHE "$app/Contents/Resources/"
[ -f dist/THIRD_PARTY_LICENSES.html ] && cp dist/THIRD_PARTY_LICENSES.html "$app/Contents/Resources/"

target/release/MrPhotoPrint --write-logo 1024 "$work/logo.png"
for s in 16 32 128 256 512; do
    sips -z $s $s "$work/logo.png" --out "$work/icon.iconset/icon_${s}x${s}.png" >/dev/null
    sips -z $((s * 2)) $((s * 2)) "$work/logo.png" --out "$work/icon.iconset/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$work/icon.iconset" -o "$app/Contents/Resources/icon.icns"

cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>Mr. PhotoPrint</string>
  <key>CFBundleDisplayName</key><string>Mr. PhotoPrint</string>
  <key>CFBundleIdentifier</key><string>io.github.mrmarkus42.mr-photoprint</string>
  <key>CFBundleExecutable</key><string>MrPhotoPrint</string>
  <key>CFBundleIconFile</key><string>icon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>CFBundleDevelopmentRegion</key><string>en</string>
  <key>CFBundleLocalizations</key><array><string>en</string><string>de</string></array>
  <key>LSMinimumSystemVersion</key><string>12.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.photography</string>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
plutil -lint "$app/Contents/Info.plist"
# No paid Apple account: an "ad hoc" signature, which Apple chips need to start a program at all.
codesign --force --sign - --identifier io.github.mrmarkus42.mr-photoprint "$app"
codesign --verify --strict "$app"

rm -f "dist/$name.zip" "dist/$name.dmg"
ditto -c -k --keepParent "$app" "dist/$name.zip"
ln -s /Applications "$work/dmg/Applications"
hdiutil create -quiet -volname "Mr. PhotoPrint" -srcfolder "$work/dmg" -fs HFS+ -format UDZO "dist/$name.dmg"
ls -l dist
