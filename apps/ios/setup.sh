#!/bin/sh
set -eu

IOS_DIR="$(cd "$(dirname "$0")" && pwd)"
export DEVELOPER_DIR="${DEVELOPER_DIR:-/Applications/Xcode.app/Contents/Developer}"

if [ ! -f "$IOS_DIR/Config/Local.xcconfig" ]; then
    cp "$IOS_DIR/Config/Local.example.xcconfig" "$IOS_DIR/Config/Local.xcconfig"
    echo "Config/Local.xcconfig créé : renseigner l'équipe et le réseau, puis relancer."
    exit 1
fi
"$IOS_DIR/build-core.sh"
cd "$IOS_DIR"
xcodegen generate --quiet
open Sway.xcodeproj
