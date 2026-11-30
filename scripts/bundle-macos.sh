#!/bin/sh
# Usage: bundle-macos.sh <binary> <version> <out-dir>
set -eu

[ $# -eq 3 ] || { echo "usage: $0 <binary> <version> <out-dir>" >&2; exit 2; }
bin=$1
version=$2
out=$3

root=$(cd "$(dirname "$0")/.." && pwd)
app="$out/Cube Solver.app"

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$bin" "$app/Contents/MacOS/cube-solver"
cp "$root/packaging/icons/AppIcon.icns" "$app/Contents/Resources/AppIcon.icns"
sed "s/@VERSION@/$version/g" "$root/packaging/macos/Info.plist" > "$app/Contents/Info.plist"

# Ad-hoc signing: no paid certificate, so Gatekeeper still asks on first open.
codesign --force --deep --sign - "$app"
codesign --verify --deep --strict --verbose=2 "$app"

dmg="$out/CubeSolver-$version-macos-universal.dmg"
stage="$out/dmg-stage"
rm -rf "$dmg" "$stage"
mkdir -p "$stage"
ditto "$app" "$stage/Cube Solver.app"
ln -s /Applications "$stage/Applications"
cp "$root/LICENSE" "$stage/LICENSE"
hdiutil create -volname "Cube Solver" -srcfolder "$stage" -ov -format UDZO "$dmg"
rm -rf "$stage"
echo "$dmg"
