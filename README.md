# Peek Run

An endless side-scroller: Peek, a pixel-art cat girl, runs through six lands eating fish. One program with everything inside it (pictures, typeface, the songs).

At the far end of the Barrens, the last and hardest land, the Bone Dragon rises out of the ground: a wall of ribs on the right that spits
bones. Peek picks up a bone lying in its arena and swings it (X or a click) to hit them back into its mouth; twenty hits and it falls to
bits. Then the run goes round again from the meadow, with half as many critters again and no stars, and beating the dragon a second time
wins it. A clock over the view says how long the run has taken, and the fastest win is kept.

## Build and run

    cargo build --release
    ./target/release/peekrun

Needs Rust, and from the system only ALSA (`libasound`) and `libudev` (with their headers to build: `alsa-lib`/`libasound2-dev`,
`systemd-libs`/`libudev-dev`). Draws with Vulkan or OpenGL, on Wayland or X11. `./install.sh` puts it in `~/.local` with an icon and a
menu entry; `./install.sh --remove` takes it away.

## Keys

Left/Right or A/D run · Space, Up, W or Z jump (hold to jump higher) · X, F or a click bite, as a shark (or swing the dragon's bone) ·
P or Esc pause · R start over · M sound · Enter start · Q close. A game controller works too.

The best score, the fastest win and easy mode are kept in `~/.local/share/peekrun/peekrun.json`.

## In a browser

    web/build.sh              # makes web/dist: a folder to put on any web server as it is
    web/build.sh serve        # and serves it at http://localhost:8017
    web/build.sh serve lan    # the same, to the whole network: a phone on the same Wi-Fi can open it

The same game, compiled to WebAssembly: drawn with WebGPU, or WebGL where there is none. On a phone or a tablet, what a finger
presses is drawn over the view (left and right under the left thumb, jump under the right, the jaws once she is a shark), and
"Add to Home Screen" opens it without the browser's bars. Each song is fetched when its land is first reached; the best score is
kept by the browser. Needs Rust's `wasm32-unknown-unknown` target and `wasm-bindgen-cli` (see the top of `web/build.sh`).
In the page's address, `?demo=0..9|b|e&land=0..5` makes the game play itself, and `?touch` shows what fingers press without one.

## Tests (no window, no sound)

    peekrun --shot out.png [--at SECONDS] [--size WxH]    # with PEEK_DEMO=0..9 the game plays itself; b: at the dragon, e: the second time, nearly beaten
    peekrun --bench [FRAMES]

## Licence

MIT (see `LICENSE`). The typeface, Space Grotesk, is under the SIL Open Font License (`assets/SpaceGrotesk-OFL.txt`).
Written with the help of an AI assistant (Claude).
