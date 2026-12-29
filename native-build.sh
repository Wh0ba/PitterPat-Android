#!/usr/bin/env bash
# Linux x86_64. See README for Rust targets and Android SDK/NDK versions.
set -euo pipefail
cd "$(dirname "$0")"
[[ ! -x toolchain/rust/bin/rustc ]] || export PATH="$PWD/toolchain/rust/bin:$PATH"
ndk="${ANDROID_NDK_HOME:-${ANDROID_NDK_ROOT:-$PWD/toolchain/android-ndk-r28c}}"
bin="$ndk/toolchains/llvm/prebuilt/linux-x86_64/bin"
cache="$PWD/native-out/cache"
mkdir -p "$cache" toolchain
crate=toolchain/glam-0.34.4.crate
if [[ ! -f "$crate" ]]; then
    curl -fsSL --retry 3 "https://static.crates.io/crates/glam/glam-0.34.4.crate" -o "$crate.tmp"
    mv "$crate.tmp" "$crate"
fi
echo "b93da4f759d49f7398a60c73c09a2a417115ca8056950037a3a7a8fa236ae73c  $crate" | sha256sum -c -
tar xzf "$crate" -C "$cache"
export CARGO_PKG_VERSION=0.7.0
fingerprint="$(
    { rustc -vV; sha256sum "$crate" "$0"
      find upstream/crates/core/src upstream/assets/gaits -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum
    } | sha256sum | cut -c1-16
)"

build_one() (
    set -e
    abi="$1"
    if [[ "$abi" == check ]]; then abi=host; fi
    case "$abi" in
        arm64-v8a)   target=aarch64-linux-android ;;
        x86_64)      target=x86_64-linux-android ;;
        armeabi-v7a) target=armv7-linux-androideabi ;;
        x86)         target=i686-linux-android ;;
        host)        target="$(rustc -vV | awk '/^host:/{print $2}')" ;;
        *) echo "Unknown ABI $abi" >&2; exit 2 ;;
    esac
    out="$PWD/native-out/lib/$abi"
    link=()
    if [[ "$abi" == host ]]; then
        out="$PWD/native-out/host"
    else
        clang="$bin/${target/armv7-/armv7a-}26-clang"
        [[ -x "$clang" ]] || { echo "Set ANDROID_NDK_HOME to Android NDK r28c or newer. Missing $clang" >&2; exit 1; }
        link=(-C "linker=$clang" -C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,-z,defs)
    fi
    echo "Building PitterPat for $abi"
    dir="$cache/$target-$fingerprint"
    mkdir -p "$out" "$dir"
    panic=abort
    # Host library is also linked into Rust's test runner, which requires unwind.
    if [[ "$abi" == host ]]; then panic=unwind; fi
    compile=(rustc --target "$target" --edition=2024 -C opt-level=3 -C "panic=$panic" -C debuginfo=0)
    if [[ ! -f "$dir/done" ]]; then
        "${compile[@]}" --crate-name glam --crate-type rlib --cfg 'feature="std"' --cfg 'feature="u32"' --cfg 'feature="i32"' \
            "$cache/glam-0.34.4/src/lib.rs" -o "$dir/libglam.rlib"
        "${compile[@]}" --crate-name pitterpat_core --crate-type rlib \
            --extern "glam=$dir/libglam.rlib" upstream/crates/core/src/lib.rs -o "$dir/libpitterpat_core.rlib"
        touch "$dir/done"
    fi
    tmp="$(mktemp -d "$dir/build.XXXXXXXX")"
    trap 'rm -rf "$tmp"' EXIT
    "${compile[@]}" --crate-name pitterpat --crate-type cdylib --extern "pitterpat_core=$dir/libpitterpat_core.rlib" \
        -L "dependency=$dir" "${link[@]}" -C strip=symbols -C link-arg=-Wl,-soname,libpitterpat.so \
        native/lib.rs -o "$tmp/libpitterpat.so"
    nm -D --defined-only "$tmp/libpitterpat.so" | grep -E 'Java_com_wh0ba_pitterpat_1android_|JNI_OnLoad' >/dev/null
    mv "$tmp/libpitterpat.so" "$out/libpitterpat.so"
    if [[ "$1" == check ]]; then
        "${compile[@]}" --extern "pitterpat_core=$dir/libpitterpat_core.rlib" \
            -L "dependency=$dir" native/check.rs -o "$tmp/check"
        "$tmp/check"
        rustc --target "$target" --edition=2024 -C opt-level=2 \
            --extern "pitterpat_core=$dir/libpitterpat_core.rlib" -L "dependency=$dir" \
            --test native/lib.rs -o "$tmp/native-tests"
        "$tmp/native-tests"
    fi
)
if (( $# == 0 )); then set -- arm64-v8a x86_64 armeabi-v7a x86; fi
pids=()
for abi in "$@"; do
    build_one "$abi" &
    pids+=("$!")
done
failed=0
for pid in "${pids[@]}"; do wait "$pid" || failed=1; done
exit "$failed"
