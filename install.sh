#!/bin/sh
# Builds Peek Run and puts it in ~/.local (or $PREFIX): the program, its icon and its entry in the applications menu.
#   ./install.sh            install        ./install.sh --remove   take it away again (what it saved stays)
# $CARGO_TARGET_DIR says where it is built (target/ here, without it).
set -e
cd "$(dirname "$0")"
PREFIX="${PREFIX:-$HOME/.local}"
BIN="$PREFIX/bin/peekrun"
APP="$PREFIX/share/applications/peekrun.desktop"
ICON="$PREFIX/share/icons/hicolor/scalable/apps/peekrun.svg"
caches() {
    command -v update-desktop-database > /dev/null 2>&1 && update-desktop-database "$(dirname "$APP")" 2> /dev/null || true
    command -v gtk-update-icon-cache > /dev/null 2>&1 && [ -f "$PREFIX/share/icons/hicolor/index.theme" ] && gtk-update-icon-cache -q -t -f "$PREFIX/share/icons/hicolor" 2> /dev/null || true
}
if [ "${1:-}" = "--remove" ]; then
    rm -f "$BIN" "$APP" "$ICON"
    caches
    echo "Peek Run removed."
    exit 0
fi
command -v cargo > /dev/null 2>&1 || { echo "Peek Run is built with cargo: install Rust first (https://rustup.rs, or your distribution's package)" >&2; exit 1; }
cargo build --release --locked
built="${CARGO_TARGET_DIR:-target}/release/peekrun"
# (put in place whole, so a game that is running keeps its own copy)
install -Dm755 "$built" "$BIN.new"
mv -f "$BIN.new" "$BIN"
install -Dm644 assets/peekrun.svg "$ICON"
mkdir -p "$(dirname "$APP")"
# The path is quoted in the entry only when it has to be.
exe=$BIN
case $exe in *[!A-Za-z0-9/._+-]*) exe="\"$exe\"" ;; esac
cat > "$APP" <<END
[Desktop Entry]
Type=Application
Version=1.0
Name=Peek Run
GenericName=Side-scrolling Game
Comment=Run, jump and eat fish with Peek
Exec=$exe
Icon=peekrun
Terminal=false
Categories=Game;ArcadeGame;
Keywords=game;cat;run;jump;platformer;fish;peek;
StartupWMClass=peekrun
END
caches
echo "Peek Run installed: $BIN"
