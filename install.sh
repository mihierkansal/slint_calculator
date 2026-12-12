#!/bin/sh
set -eu
 
APP_NAME="Slint Calculator"
BIN_NAME="slint_calculator"
APP_ID="io.github.mihierkansal.SlintCalculator"
 
BIN_DIR="$HOME/.local/bin"
DESKTOP_DIR="$HOME/.local/share/applications"

 echo "Building $BIN_NAME..."
cargo build --release

 mkdir -p "$BIN_DIR" "$DESKTOP_DIR"

 echo "Installing binary to $BIN_DIR/$BIN_NAME..."
install -m 755 "target/release/$BIN_NAME" "$BIN_DIR/$BIN_NAME"

 echo "Writing $DESKTOP_DIR/$APP_ID.desktop..."
cat <<EOF > "$DESKTOP_DIR/$APP_ID.desktop"
[Desktop Entry]
Version=1.0
Type=Application
Name=$APP_NAME
Exec=$BIN_DIR/$BIN_NAME
Icon=accessories-calculator
Terminal=false
Categories=Utility;
StartupNotify=true
EOF

 if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$DESKTOP_DIR"
fi
 