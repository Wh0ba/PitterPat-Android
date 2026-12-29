#!/bin/sh
set -eu

REPO=https://github.com/RephlexZero/pitterpat
FROM=${PITTERPAT_FROM:-$REPO/releases/latest/download}
ID=io.github.rephlexzero.pitterpat

fail() {
    echo "pitterpat: $1" >&2
    exit 1
}

fetch() {
    case "$1" in
        https://*) ONLY='=https' ;;
        file://*) ONLY='=file' ;;
        *) fail "downloads only over https, not from $1" ;;
    esac
    if command -v curl >/dev/null; then
        curl --proto "$ONLY" -fsSL "$1" -o "$2"
    elif command -v wget >/dev/null; then
        wget -qO "$2" "$1"
    else
        fail "needs curl or wget"
    fi || fail "could not download $1"
}

check() {
    if command -v sha256sum >/dev/null; then
        sha256sum -c -
    else
        shasum -a 256 -c -
    fi >/dev/null 2>&1 || fail "the download is damaged, please try again"
}

stop() {
    if [ -x "$BIN/pitterpat" ]; then
        "$BIN/pitterpat" quit || true
        sleep 2
    fi
}

uninstall() {
    if [ -x "$BIN/pitterpat" ]; then
        "$BIN/pitterpat" autostart off || true
        "$BIN/pitterpat" cursor off || true
    fi
    stop
    rm -f "$BIN/pitterpat"
    if [ "$SYSTEM" = Darwin ]; then
        rm -rf "$HOME/Applications/Pitterpat.app" "$HOME/Library/Application Support/pitterpat"
    else
        rm -f "$DATA/applications/$ID.desktop" "$DATA/icons/hicolor/512x512/apps/$ID.png"
        rm -rf "$DATA/gnome-shell/extensions/pitterpat@rephlexzero.github.io" "${XDG_CONFIG_HOME:-$HOME/.config}/pitterpat"
    fi
    echo "Pitterpat is gone. Bye!"
}

install_linux() {
    mkdir -p "$DATA/applications" "$DATA/icons/hicolor/512x512/apps"
    mv -f "$TMP/pitterpat" "$BIN/pitterpat"
    mv -f "$TMP/icon.png" "$DATA/icons/hicolor/512x512/apps/$ID.png"
    cat >"$DATA/applications/$ID.desktop" <<END
[Desktop Entry]
Type=Application
Name=Pitterpat
Comment=A small animal that follows your cursor
Exec="$BIN/pitterpat"
Icon=$ID
Categories=Utility;
Terminal=false
END
    nohup "$BIN/pitterpat" >/dev/null 2>&1 &
}

install_mac() {
    mkdir -p "$HOME/Applications"
    rm -rf "$HOME/Applications/Pitterpat.app"
    mv "$TMP/Pitterpat.app" "$HOME/Applications/Pitterpat.app"
    ln -sf "$HOME/Applications/Pitterpat.app/Contents/MacOS/pitterpat" "$BIN/pitterpat"
    open "$HOME/Applications/Pitterpat.app"
}

main() {
    SYSTEM=$(uname -s)
    BIN=$HOME/.local/bin
    DATA=${XDG_DATA_HOME:-$HOME/.local/share}
    if [ "${1:-}" = uninstall ]; then
        uninstall
        return
    fi
    case "$SYSTEM $(uname -m)" in
        "Linux x86_64") FILE=pitterpat-linux-x64.tar.gz ;;
        "Linux aarch64") FILE=pitterpat-linux-arm64.tar.gz ;;
        Darwin*) FILE=pitterpat-macos-universal.tar.gz ;;
        *) fail "there is no build for $SYSTEM $(uname -m) yet, but you can build it from $REPO" ;;
    esac
    TMP=$(mktemp -d)
    trap 'rm -rf "$TMP"' EXIT
    fetch "$FROM/$FILE" "$TMP/$FILE"
    fetch "$FROM/SHA256SUMS" "$TMP/SHA256SUMS"
    (cd "$TMP" && grep " $FILE\$" SHA256SUMS | check)
    tar -xzf "$TMP/$FILE" -C "$TMP"
    mkdir -p "$BIN"
    stop
    if [ "$SYSTEM" = Darwin ]; then install_mac; else install_linux; fi
    echo "Pitterpat is on its way. Look in your tray to change its animal, or to stop it."
    case ":$PATH:" in
        *":$BIN:"*) ;;
        *) echo "For the pitterpat command, add $BIN to your PATH." ;;
    esac
}

main "$@"
