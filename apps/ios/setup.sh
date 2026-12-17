#!/bin/sh
set -eu

IOS_DIR="$(cd "$(dirname "$0")" && pwd)"
export DEVELOPER_DIR="${DEVELOPER_DIR:-/Applications/Xcode.app/Contents/Developer}"

"$IOS_DIR/build-core.sh"
cd "$IOS_DIR"
xcodegen generate --quiet
open Bfnw.xcodeproj
