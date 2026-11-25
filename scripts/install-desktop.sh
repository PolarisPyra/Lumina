#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
ICON_DIR="$PROJECT_DIR/crates/margrete-app/assets/icon"
BIN_PATH="$PROJECT_DIR/target/release/margrete"

DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
APPS_DIR="$DATA_HOME/applications"
MIME_DIR="$DATA_HOME/mime"
ICONS_DIR="$DATA_HOME/icons/hicolor"

if [[ "${1:-}" == "--uninstall" ]]; then
    rm -f "$APPS_DIR/margrete.desktop"
    rm -f "$MIME_DIR/packages/margrete.xml"
    for sz in 16 32 48 64 128 256; do
        rm -f "$ICONS_DIR/${sz}x${sz}/apps/margrete.png"
        rm -f "$ICONS_DIR/${sz}x${sz}/mimetypes/application-x-margrete-chart.png"
    done
    command -v update-mime-database >/dev/null 2>&1 && update-mime-database "$MIME_DIR" || true
    command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APPS_DIR" || true
    command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -f -t "$ICONS_DIR" || true
    echo "Uninstalled Margrete desktop entry, icons, and .mgxc MIME association."
    exit 0
fi

mkdir -p "$APPS_DIR" "$MIME_DIR/packages"
for sz in 16 32 48 64 128 256; do
    mkdir -p "$ICONS_DIR/${sz}x${sz}/apps" "$ICONS_DIR/${sz}x${sz}/mimetypes"
    install -m 644 "$ICON_DIR/margrete-${sz}.png" "$ICONS_DIR/${sz}x${sz}/apps/margrete.png"
    install -m 644 "$ICON_DIR/margrete-${sz}.png" "$ICONS_DIR/${sz}x${sz}/mimetypes/application-x-margrete-chart.png"
done

cat > "$MIME_DIR/packages/margrete.xml" << 'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
  <mime-type type="application/x-margrete-chart">
    <comment>Margrete Chart File</comment>
    <comment xml:lang="ja">Margrete 譜面ファイル</comment>
    <icon name="application-x-margrete-chart"/>
    <generic-icon name="margrete"/>
    <magic priority="60">
      <match type="string" offset="0" value="MGXC"/>
    </magic>
    <glob-deleteall/>
    <glob pattern="*.mgxc"/>
  </mime-type>
</mime-info>
EOF

cat > "$APPS_DIR/margrete.desktop" << EOF
[Desktop Entry]
Type=Application
Name=Margrete
GenericName=Chart Editor
Comment=CHUNITHM / UMIGURI chart editor (Rust port)
Exec=$BIN_PATH %f
Icon=margrete
Terminal=false
Categories=AudioVideo;Audio;Utility;
MimeType=application/x-margrete-chart;
StartupWMClass=margrete
StartupNotify=true
EOF

update-mime-database "$MIME_DIR"
update-desktop-database "$APPS_DIR"
xdg-mime default margrete.desktop application/x-margrete-chart
touch "$ICONS_DIR"
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t "$ICONS_DIR" || true
fi
if command -v kbuildsycoca6 >/dev/null 2>&1; then
    kbuildsycoca6 --noincremental >/dev/null 2>&1 || true
elif command -v kbuildsycoca5 >/dev/null 2>&1; then
    kbuildsycoca5 --noincremental >/dev/null 2>&1 || true
fi
if command -v dbus-send >/dev/null 2>&1; then
    dbus-send --session --type=signal /KIconLoader org.kde.KIconLoader.iconChanged int32:0 >/dev/null 2>&1 || true
fi

echo "Installed Margrete desktop entry, Rust-orange icons, and .mgxc association."
