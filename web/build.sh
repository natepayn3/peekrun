#!/bin/sh
# Makes the page Peek Run is played on in a browser: web/dist, a folder to put on any web server as it is.
#
#   web/build.sh            build it
#   web/build.sh serve      build it, then serve it to this computer at http://localhost:8017 (python3)
#   web/build.sh serve lan  the same, to everything on the network: a phone on the same Wi-Fi opens http://<this computer's address>:8017
#   web/build.sh deploy     build it, then put it on Vercel as the project "peekrun" (needs the vercel tool, logged in)
#
# Needs: Rust's wasm32-unknown-unknown target (rustup target add wasm32-unknown-unknown; on Arch, the rust-wasm package), and the
# wasm-bindgen tool of the same version as the wasm-bindgen in Cargo.lock (cargo install wasm-bindgen-cli --version …).
# Where neither can be installed for the whole system, both are looked for in ~/.local/share/peekrun-web too (or $PEEKRUN_WEB); on Arch the
# target is fetched there, and fetched again when Rust is updated.
set -e
cd "$(dirname "$0")/.."
own=${PEEKRUN_WEB:-$HOME/.local/share/peekrun-web}
PATH="$own/bin:$own/node/node_modules/.bin:$PATH"

target=wasm32-unknown-unknown

# On Arch, without being root: the rust-wasm package that goes with the Rust that is installed, fetched, its signature checked, and laid out
# in $own/sysroot. (Installed for the whole system it needs none of this, and is kept in step by pacman: pacman -S rust-wasm)
arch_target() {
    ver=$(pacman -Q rust 2>/dev/null | awk '{ print $2 }')
    url=$(pacman -Sp rust-wasm 2>/dev/null | grep "/rust-wasm-$ver-" || true)
    if [ -z "$ver" ] || [ -z "$url" ]; then
        echo "peek run · no rust-wasm to go with rust $ver: bring the system up to date, or pacman -S rust-wasm" >&2
        exit 1
    fi
    echo "peek run · Rust is now $ver: fetching the wasm target that goes with it"
    new=$own/sysroot.new
    rm -rf "$new"
    mkdir -p "$new"
    curl -fsSL --retry 2 -o "$new/package" "$url"
    curl -fsSL --retry 2 -o "$new/package.sig" "$url.sig"
    if ! pacman-key --verify "$new/package.sig" "$new/package" >/dev/null 2>&1; then
        echo "peek run · what was fetched is not signed by Arch: $url" >&2
        rm -rf "$new"
        exit 1
    fi
    bsdtar -xf "$new/package" -C "$new" --strip-components 1 "usr/lib/rustlib/$target"
    rm -f "$new/package" "$new/package.sig"
    rustc --version > "$new/made-for"
    rm -rf "$own/sysroot"
    mv "$new" "$own/sysroot"
}
if ! [ -d "$(rustc --print sysroot)/lib/rustlib/$target" ]; then
    # (that copy is good only for the very build of Rust it was made for: another, even of the same version, will not have it)
    has=$(cat "$own/sysroot/made-for" 2>/dev/null || true)
    if [ "$has" != "$(rustc --version)" ] && command -v pacman >/dev/null; then
        arch_target
    fi
    if [ "$(cat "$own/sysroot/made-for" 2>/dev/null)" = "$(rustc --version)" ]; then
        export RUSTFLAGS="--sysroot $own/sysroot $RUSTFLAGS"
    else
        echo "peek run · Rust has no $target target here: rustup target add $target (on Arch: pacman -S rust-wasm)" >&2
        exit 1
    fi
fi
want=$(awk '/^name = "wasm-bindgen"$/ { getline; gsub(/[^0-9.]/, ""); print; exit }' Cargo.lock)
if ! command -v wasm-bindgen >/dev/null || [ "$(wasm-bindgen --version | awk '{ print $2 }')" != "$want" ]; then
    echo "peek run · wasm-bindgen $want is wanted: cargo install wasm-bindgen-cli --version $want" >&2
    exit 1
fi

cargo build --release --target $target
rm -rf web/dist
mkdir -p web/dist/songs
wasm-bindgen --target web --no-typescript --out-dir web/dist --out-name peekrun target/$target/release/peekrun.wasm
# (smaller, where the tool for it is there)
if command -v wasm-opt >/dev/null; then
    wasm-opt -Oz -o web/dist/peekrun_bg.wasm web/dist/peekrun_bg.wasm
fi
cp web/index.html web/manifest.json web/icon.png web/sound.js web/dist/
cp assets/peekrun.svg web/dist/icon.svg
cp assets/songs/*.ogg web/dist/songs/
echo "peek run · the page is in web/dist ($(du -sh web/dist | cut -f1), $(du -h web/dist/peekrun_bg.wasm | cut -f1) of it the game)"

if [ "$1" = serve ]; then
    if [ "$2" = lan ]; then
        echo "peek run · http://$(ip route get 1.1.1.1 2>/dev/null | awk '{ for (i = 1; i < NF; i++) if ($i == "src") print $(i + 1) }'):8017 (anything on this network can open it)"
        exec python3 -m http.server 8017 --bind 0.0.0.0 --directory web/dist
    fi
    echo "peek run · http://localhost:8017"
    exec python3 -m http.server 8017 --bind 127.0.0.1 --directory web/dist
fi

if [ "$1" = deploy ]; then
    vercel link --yes --project peekrun --cwd web/dist
    exec vercel deploy --prod --yes --cwd web/dist
fi
