# Peek Run

An endless side-scroller: Peek, a pixel-art cat girl, runs through six lands eating fish. One program with everything inside it (pictures, typeface, the songs).

Each land has its own critters. The meadow: dust bunnies and hopping cucumbers. The ice: those, and burrs that roll, all spikes (they
cannot be landed on, only jumped over, or bitten, slashed, or touched with a star). The desert: all of those, cucumbers most of all, with
vultures that swoop down into her way and up out of it (run under one while it is high, or land on it while it is low) and llamas that
stand and spit at where she is (keep moving). The lava cave: nothing but bats, many of them, swooping as the vultures do. The neon city:
nothing but robot vacuums. The Barrens: dust bunnies, cucumbers, burrs and vultures, all of them their own bones. And more is in the way:
in the cave rock falls from above where a mark flashing on the ground says it will, some ledges are cracked and crumble a moment after she
lands on them, and in the pits of the cave, the city and the Barrens a blob of what the pit is full of leaps out again and again, so the
jump over it has to be timed.

Winged boots (a violet bubble) let whoever runs jump once more in the air, for a while. Among the stretches made up as she goes are others drawn by hand for each land (src/pieces.rs).
Hurt, the Bone Dragon also shakes bones down from the sky with its roar, and breathes fire along the ground wherever it glows, all but the far end of the arena: run back there, and afterwards it is spent, its head down, there to be hit.

A fall into a pit costs a heart (and the size and speed that catnip, or the oni's mask, gave her), and she comes back in a bubble, floating over the nearest ground she can stand on: it can be steered a
little, and bursts after a moment (or when she jumps), letting her down.

She starts with three hearts; one lost comes back after a while, and every hundred fish is one more to have (six at most). The score is a
point a metre, ten a fish (a golden one counts as five) and fifteen a critter, and more for the dragon. With easy mode on (the switch on
the title), running out of hearts does not end the run: she starts the land she is in again, or, at the dragon, the fight.

At the far end of the Barrens, the last and hardest land, the Bone Dragon rises out of the ground: a wall of ribs on the right that spits
bones. Peek picks up a bone lying in its arena and swings it (X or a click) to hit them back into its mouth; twenty hits and it falls to
bits. Then the run goes round again from the meadow, with half as many critters again and no stars, and beating the dragon a second time
wins it. A clock over the view says how long the run has taken, and the fastest win is kept.

Once the dragon has been beaten, Akane the oni (silver hair, black horns banded with red, a sword at her hip) can run in Peek's place:
their pictures are on the title under the game's name, and a click, a tap or Left/Right chooses (the painting behind is of whoever is chosen; Peek, until Akane is chosen, and then whoever was chosen last). She has a sword where Peek
has teeth: X (or a click) slashes at any time, and a critter right in front of her is gone. There are no stars for her; where Peek
finds catnip she finds an oni's mask (it does the same: she is big for a while), and where Peek would find a shark she finds a red katana, worn across her back for a while, which makes her slash reach far. At the dragon she needs no
bone: her sword sends its bones back, from close to (or from far, with the katana). Her meadow (and the title, while she is the
one chosen) has a song of its own, Dark Sky; the other lands' songs are the same for both.

Her world is her own in other ways. It is always night, and a blood moon comes on as she nears the dragon: it grows and reddens, the sky
with it, and under it there are more critters (up to 60% more by the dragon, on top of the second round's), quicker (up to 20%), and red.
Beaten, it is pale again for the second round. Each critter she cuts down without being hurt between is worth ten points more than the
last (her streak, written under the count; up to a hundred more). She gathers spirit flames where Peek eats fish (red, the rare one blue),
and red petals drift on the air in every land.

Her dragon is another fight. It bursts out of the ground on its wings, she is lifted off her feet after it, and the two of them have it out
in the air, the way of the old shooting games: Up and Down fly her (Left and Right a little forward and back), what it shoots comes at her
from the right, its fire is to be kept clear of, and its bones, each in a pale light, are to be sent back into its mouth with her sword
(thirty-two hits, for hers).
Hurt, it has balls of fire that burst into rings, a flight right across the view (the lane it will take glows first), and a beam as wide as
the view, after which it is spent a while: fly in and cut.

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

Left/Right or A/D run · Space, Up, W or Z jump (hold to jump higher) · Down or S drop through a ledge · X, F, J or a click bite, as a shark (or swing the dragon's bone;
Akane: slash; and in the air Up and Down fly her) ·
P or Esc pause · R start over · M sound · Enter start · Q close. A game controller works too.

The best score, the fastest win, easy mode, whether the dragon has been beaten and who runs are kept in `~/.local/share/peekrun/peekrun.json`
(or under `$XDG_DATA_HOME`, where that is set).

## In a browser

    web/build.sh              # makes web/dist: a folder to put on any web server as it is
    web/build.sh serve        # and serves it at http://localhost:8017
    web/build.sh serve lan    # the same, to the whole network: a phone on the same Wi-Fi can open it

The same game, compiled to WebAssembly: drawn with WebGPU, or WebGL where there is none. On a phone or a tablet, what a finger
presses is drawn over the view (left and right under the left thumb, jump under the right, the jaws once she is a shark, or
Akane's sword; while she flies, up and down under the left thumb), and "Add to Home Screen" opens it without the browser's bars. Each song is fetched when its land is first reached; the best score is
kept by the browser. Needs Rust's `wasm32-unknown-unknown` target and `wasm-bindgen-cli` (see the top of `web/build.sh`).
In the page's address, `?demo=0..9|b|e|f|n&land=0..5` makes the game play itself, and `?touch` shows what fingers press without one.

## Tests (no window, no sound)

    peekrun --shot out.png [--at SECONDS] [--size WxH]    # with PEEK_DEMO=0..9 the game plays itself; b: at the dragon, e: the second time, nearly beaten; f: at it with hearts to spare; n: standing still among critters and things in the way
                                                          # PEEK_LAND=0..5 (with PEEK_DEMO): in that land
                                                          # PEEK_WHO=1: Akane runs (and nothing is kept)
    peekrun --bench [FRAMES]                              # how long frames take to make ready
    cargo test                                            # the rules, and that every song plays

## Licence

The code is MIT (see `LICENSE`).

**The music is not.** Every song in `assets/songs` is by natepayn3, all rights reserved: play it in the game, but do not reuse it (see `LICENSE-MUSIC.md`).

The typeface, Space Grotesk, is under the SIL Open Font License (`assets/SpaceGrotesk-OFL.txt`).
Written with the help of an AI assistant (Claude).
