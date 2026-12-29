#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ -x toolchain/java/bin/javac ]]; then export PATH="$PWD/toolchain/java/bin:$PATH"; fi
temp="$(mktemp -d)"
trap 'rm -rf "$temp"' EXIT
javac -d "$temp" app/src/main/java/com/wh0ba/pitterpat_android/Roam.java tests/RoamCheck.java
java -cp "$temp" com.wh0ba.pitterpat_android.RoamCheck
