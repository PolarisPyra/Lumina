#!/usr/bin/env bash
# Screenshots the port in a nested, headless KWin, to compare it with run-original.sh's shots.
#
#   shot-port.sh STEP...   steps: click:X,Y  rclick:X,Y  press:X,Y  release  move:X,Y  key:KEYSYM
#                                 keydown:KEYSYM  keyup:KEYSYM  wheel:up  wheel:down
#                                 shot:NAME (written to shots/NAME.png)  screen:NAME  title  windows
#                                 cursor  cursor:NAME
#
# KEYSYM is an X keysym or a chord such as Control_L+z (see tools/xclick.py).
#
# KWin runs with --virtual on its own D-Bus session and starts its own Xwayland, so the clicks
# (XTest, tools/xclick.py) and the screenshots never touch the desktop. X and Y are on the
# nested screen, where the window's client area begins at (0, 28); shots are of the window
# alone, so their coordinates are client coordinates. A shot named `port-start` is always taken
# first. A shot while the button is held ends the drag, as the window then sees the pointer
# move without it. `screen:NAME` shoots the whole nested screen instead, to catch the port's
# other windows, such as a dialog; it shows transparent areas as black. `title` appends the
# window title to .title.log, and `windows` the id, position and size of every window to
# .windows.log, and `cursor` the name and image hash of the cursor shown to .cursor.log;
# `cursor:NAME` also writes the cursor's image to shots/cursor-NAME.png.
# Like a shot, `cursor` ends a held drag, so it can only be the last step of one. PORT_ARGS,
# if set, are passed to the port, for example a chart to open:
# `PORT_ARGS=target/test-scratch/x.mgxc shot-port.sh key:Control_L+s title`. PORT_LANG (default
# en_US, as the original's reference shots) is written to the preferences' conf before the start,
# and the app dir is the original's install, whose i18n/lang_list lists it. Xvfb cannot be
# used instead: it has no DRI3, and the GPU-drawn window stays black.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"

if [ -z "${SHOT_PORT_INSIDE:-}" ]; then
    SHOT_PORT_INSIDE=1 exec timeout 120 dbus-run-session -- kwin_wayland --virtual --xwayland \
        --socket margrete-shot --width 1280 --height 800 --no-lockscreen --no-global-shortcuts \
        --exit-with-session "$0 $*" >"$HERE/.kwin.log" 2>&1
fi

cd "$ROOT"
xclick() { re/tools/.venv/bin/python -I re/tools/xclick.py "$DISPLAY" "$@"; }
# PORT_ARGS, unquoted, are the arguments of the port, such as a chart to open. The preferences
# go to target/test-scratch/config, not to ~/.config.
mkdir -p target/test-scratch/config/inonote/Margrete
printf '[app]\r\nlang=%s\r\n' "${PORT_LANG:-en_US}" >target/test-scratch/config/inonote/Margrete/conf
# shellcheck disable=SC2086
env -u WAYLAND_DISPLAY XDG_CONFIG_HOME="$ROOT/target/test-scratch/config" MARGRETE_APP_DIR="$(dirname "$ROOT")" target/debug/margrete ${PORT_ARGS:-} >"$HERE/.port.log" 2>&1 &
sleep 5
win=$(xprop -root _NET_ACTIVE_WINDOW | sed 's/.*# //;s/,.*//')
shot() { import -window "$win" "$HERE/shots/$1.png"; }
# Xwayland cannot capture its root window, so the windows are shot one by one and laid out on
# a black screen, without their title bars.
screen() {
    local layers=() id x y w h
    while read -r id x y w h; do
        import -window "$id" "$HERE/.window-$id.png"
        layers+=("$HERE/.window-$id.png" -geometry "+$x+$y" -composite)
    done < <(xclick windows)
    magick -size 1280x800 xc:black "${layers[@]}" "$HERE/shots/$1.png"
    rm -f "$HERE"/.window-*.png
}
rm -f "$HERE/.title.log" "$HERE/.windows.log" "$HERE/.cursor.log"
shot port-start
for step in "$@"; do
    case "$step" in
    move:*) at=${step#move:}; xclick move "${at%,*}" "${at#*,}" ;;
    click:*) at=${step#click:}; xclick click "${at%,*}" "${at#*,}" ;;
    rclick:*) at=${step#rclick:}; xclick rclick "${at%,*}" "${at#*,}" ;;
    press:*) at=${step#press:}; xclick press "${at%,*}" "${at#*,}" ;;
    release) xclick release ;;
    key:*) xclick key "${step#key:}" ;;
    keydown:*) xclick keydown "${step#keydown:}" ;;
    keyup:*) xclick keyup "${step#keyup:}" ;;
    wheel:*) xclick wheel "${step#wheel:}" ;;
    shot:*) shot "${step#shot:}" ;;
    screen:*) screen "${step#screen:}" ;;
    title) xprop -id "$win" _NET_WM_NAME >>"$HERE/.title.log" ;;
    windows) { xclick windows; echo; } >>"$HERE/.windows.log" ;;
    cursor) xclick cursor >>"$HERE/.cursor.log" ;;
    cursor:*) xclick cursor "$HERE/shots/cursor-${step#cursor:}.png" >>"$HERE/.cursor.log" ;;
    *) echo "unknown step $step" >&2 ;;
    esac
    sleep 0.6
done
pkill -x margrete
