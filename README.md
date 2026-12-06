# Peek Run

An endless side-scroller: Peek, a pixel-art cat girl, runs through six lands eating fish. One program with everything inside it (pictures, typeface, the ground's shader, the songs).

## Build and run

    cargo build --release
    ./target/release/peekrun

Needs Rust, and from the system only ALSA (`libasound`) and `libudev` (with their headers to build: `alsa-lib`/`libasound2-dev`,
`systemd-libs`/`libudev-dev`). Draws with Vulkan or OpenGL, on Wayland or X11. `./install.sh` puts it in `~/.local` with an icon and a
menu entry; `./install.sh --remove` takes it away.

## Keys

Left/Right or A/D run · Space, Up, W or Z jump (hold to jump higher) · X, F or a click bite, as a shark ·
P or Esc pause · R start over · M sound · Enter start · Q close. A game controller works too.

The best score and easy mode are kept in `~/.local/share/peekrun/peekrun.json`.

## Tests (no window, no sound)

    peekrun --shot out.png [--at SECONDS] [--size WxH]    # with PEEK_DEMO=0..9 the game plays itself
    peekrun --bench [FRAMES]

## Licence

MIT (see `LICENSE`). The typeface, Space Grotesk, is under the SIL Open Font License (`assets/SpaceGrotesk-OFL.txt`).
Written with the help of an AI assistant (Claude).
