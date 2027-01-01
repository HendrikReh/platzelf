#!/bin/sh
set -eu
cd "$(dirname "$0")"
cargo build --locked --release
app=dist/Platzelf.app
rm -rf "$app/Contents/Resources/assets"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources/assets/grounds"
cp -f target/release/platzelf "$app/Contents/MacOS/Platzelf.new"
mv -f "$app/Contents/MacOS/Platzelf.new" "$app/Contents/MacOS/Platzelf"
cp -Rf assets/stadium assets/portraits.png "$app/Contents/Resources/assets/"
cp -f assets/grounds/*.jpg assets/grounds/*.png "$app/Contents/Resources/assets/grounds/"
cp -f art/Platzelf.icns "$app/Contents/Resources/"
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Platzelf</string>
<key>CFBundleExecutable</key><string>Platzelf</string>
<key>CFBundleIdentifier</key><string>de.platzelf.game</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleIconFile</key><string>Platzelf.icns</string>
<key>CFBundleVersion</key><string>1</string>
<key>CFBundleShortVersionString</key><string>0.2.0</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
file "$app/Contents/MacOS/Platzelf"
