#!/usr/bin/env bash
# Runs the original Margrete in a sandbox owned by this folder, to compare the port against it.
#
#   run-original.sh setup        snapshot hashes, copy Proton's Wine, make the prefix (game/ must hold the originals)
#   run-original.sh ver          triage: `wine cmd /c ver` in the prefix
#   run-original.sh run [args]   start Margrete in a headless X server on display :77
#   run-original.sh shot FILE    screenshot display :77 into FILE
#   run-original.sh stop         stop Margrete, Wine and the X server
#   run-original.sh check        compare Steam's compatibility tools and the game with the snapshot
#   run-original.sh --uninstall  remove the prefix, Proton copy and snapshot (keeps game/ and shots/)
#
# Nothing is written outside this folder: Wine runs from a copy of GE-Proton's `files/`, the
# prefix is `prefix/`, the game is a copy in `game/`, and AeDebug is off so crashes do not hang.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
GAME_SRC="$HERE/game"  # originals live only here (gitignored)
TOOLS="$HOME/.local/share/Steam/compatibilitytools.d"
PROTON="$TOOLS/GE-Proton11-11-x86_64/files"
DISPLAY_NUM=77

export WINEPREFIX="$HERE/prefix"
export WINEDEBUG=-all
export WINEDLLOVERRIDES="winemenubuilder.exe=d;mscoree=d;mshtml=d"
WINE="$HERE/proton/bin/wine"
export PATH="$HERE/proton/bin:$PATH"
export LD_LIBRARY_PATH="$HERE/proton/lib/x86_64-linux-gnu:$HERE/proton/lib/i386-linux-gnu${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"

game_hashes() {
    (cd "$GAME_SRC" && find . \( -path ./margrete-rs -o -path ./.claude \) -prune -o -type f -print0 | sort -z | xargs -0 sha256sum)
}

tools_hashes() {
    (cd "$TOOLS" && find . -type f -print0 | sort -z | xargs -0 sha256sum)
}

check() {
    game_hashes | diff -q - "$HERE/snapshot/game.sha256" >/dev/null || { echo "game folder changed" >&2; return 1; }
    tools_hashes | diff -q - "$HERE/snapshot/compatibilitytools.sha256" >/dev/null ||
        { echo "compatibilitytools.d changed" >&2; return 1; }
    echo "unchanged: game folder and compatibilitytools.d"
}

case "${1:-}" in
setup)
    mkdir -p "$HERE/snapshot"
    game_hashes >"$HERE/snapshot/game.sha256"
    tools_hashes >"$HERE/snapshot/compatibilitytools.sha256"
    [ -d "$HERE/proton" ] || cp -a "$PROTON" "$HERE/proton"
    [ -f "$GAME_SRC/Margrete.exe" ] || { echo "missing $GAME_SRC/Margrete.exe: put the original 1.9.3 files there" >&2; exit 1; }
    "$WINE" wineboot -i
    "$WINE" reg add 'HKLM\Software\Microsoft\Windows NT\CurrentVersion\AeDebug' /v Auto /t REG_SZ /d 0 /f
    "$WINE" reg add 'HKLM\Software\Wow6432Node\Microsoft\Windows NT\CurrentVersion\AeDebug' /v Auto /t REG_SZ /d 0 /f
    "$HERE/proton/bin/wineserver" -w
    check
    ;;
ver)
    "$WINE" cmd /c ver
    ;;
run)
    shift
    if ! [ -f "$HERE/xvfb.pid" ] || ! kill -0 "$(cat "$HERE/xvfb.pid")" 2>/dev/null; then
        Xvfb ":$DISPLAY_NUM" -screen 0 1280x800x24 -nolisten tcp &
        echo $! >"$HERE/xvfb.pid"
        sleep 1
    fi
    cd "$HERE/game"
    DISPLAY=":$DISPLAY_NUM" WAYLAND_DISPLAY='' "$WINE" Margrete.exe "$@"
    ;;
shot)
    DISPLAY=":$DISPLAY_NUM" import -window root "$2"
    ;;
stop)
    pkill -x Margrete.exe || true
    "$HERE/proton/bin/wineserver" -k || true
    [ -f "$HERE/xvfb.pid" ] && kill "$(cat "$HERE/xvfb.pid")" 2>/dev/null || true
    rm -f "$HERE/xvfb.pid"
    ;;
check)
    check
    ;;
--uninstall)
    "$HERE/proton/bin/wineserver" -k 2>/dev/null || true
    [ -f "$HERE/xvfb.pid" ] && kill "$(cat "$HERE/xvfb.pid")" 2>/dev/null || true
    # game/ holds the only copy of the originals and shots/ the reference exports: both are kept.
    rm -rf "$HERE/prefix" "$HERE/proton" "$HERE/snapshot" "$HERE/xvfb.pid"
    echo "removed prefix, proton and snapshot from $HERE (game/ and shots/ kept)"
    ;;
*)
    sed -n '2,10p' "$0"
    exit 2
    ;;
esac
