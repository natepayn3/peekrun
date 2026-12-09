# Peek Run

An endless side-scroller: Peek, a pixel-art cat girl, runs through six lands eating fish. One program with everything inside it (pictures, typeface, the songs).

Besides the dust bunnies, robot vacuums and hopping cucumbers, further on there are bats that swoop down into her way and up out of it
(run under one while it is high, or land on it while it is low), spray bottles that stand and squirt at where she is (keep moving), and
burrs that roll, all spikes: those cannot be landed on, only jumped over (or bitten, slashed, or touched with a star). And more is in the
way: things fall from above where a mark flashing on the ground says they will (a pine cone, an icicle, a rock, a stalactite, a sign,
a rib: each land has its own), some ledges are cracked and crumble a moment after she lands on them, and in the pits of the cave, the city
and the Barrens a blob of what the pit is full of leaps out again and again, so the jump over it has to be timed.

At the far end of the Barrens, the last and hardest land, the Bone Dragon rises out of the ground: a wall of ribs on the right that spits
bones. Peek picks up a bone lying in its arena and swings it (X or a click) to hit them back into its mouth; twenty hits and it falls to
bits. Then the run goes round again from the meadow, with half as many critters again and no stars, and beating the dragon a second time
wins it. A clock over the view says how long the run has taken, and the fastest win is kept.

Once the dragon has been beaten, Akane the oni (silver hair, black horns banded with red, a sword at her hip) can run in Peek's place:
their pictures are on the title either side of the game's name, and a click, a tap or Left/Right chooses. She has a sword where Peek
has teeth: X (or a click) slashes at any time, and a critter right in front of her is gone. There are no stars for her; where Peek
finds catnip she finds an oni's mask (it does the same: she is big for a while), and where Peek would find a shark she finds a red katana, worn across her back for a while, which makes her slash reach far. At the dragon she needs no
bone: her sword sends its bones back, from close to (or from far, with the katana). Her meadow (and the title, while she is the
one chosen) has a song of its own, Dark Sky; the other lands' songs are the same for both.

Her world is her own in other ways. It is always night, and a blood moon comes on as she nears the dragon: it grows and reddens, the sky
with it, and under it there are more critters (up to 60% more by the dragon, on top of the second round's), quicker (up to 20%), and red.
Beaten, it is pale again for the second round. Each critter she cuts down without being hurt between is worth ten points more than the
last (her streak, written under the count; up to a hundred more). She gathers spirit flames where Peek eats fish (red, the rare one blue),
and red petals drift on the air in every land.

Her sword has to be timed. A swing that meets a critter (or one of the dragon's bones) can be followed at once; a swing at nothing leaves
her open for about half a second (the wait runs down under "slash" at the top left) and ends her streak. And under the blood moon some
critters carry a ward, a pale ring round them (none at first, about a third by the dragon): the sword rings off those, and they have to be
jumped on. The red katana cuts through wards.

## Build and run

    cargo build --release
    ./target/release/peekrun

Needs Rust, and from the system only ALSA (`libasound`) and `libudev` (with their headers to build: `alsa-lib`/`libasound2-dev`,
`systemd-libs`/`libudev-dev`). Draws with Vulkan or OpenGL, on Wayland or X11. `./install.sh` puts it in `~/.local` with an icon and a
menu entry; `./install.sh --remove` takes it away.

## Keys

Left/Right or A/D run · Space, Up, W or Z jump (hold to jump higher) · X, F or a click bite, as a shark (or swing the dragon's bone;
Akane: slash) ·
P or Esc pause · R start over · M sound · Enter start · Q close. A game controller works too.

The best score, the fastest win, easy mode, whether the dragon has been beaten and who runs are kept in `~/.local/share/peekrun/peekrun.json`.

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
                                                          # PEEK_WHO=1: Akane runs (and nothing is kept)
    peekrun --bench [FRAMES]

## Licence

MIT (see `LICENSE`). The typeface, Space Grotesk, is under the SIL Open Font License (`assets/SpaceGrotesk-OFL.txt`).
Written with the help of an AI assistant (Claude).
