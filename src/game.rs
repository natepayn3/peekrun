//! Peek Run's rules: the game itself. What draws it (scene.rs) reads what is said here and knows none of them.
//!
//! Peek runs to the right through a level that is made a little ahead of her and forgotten behind her: stretches of ground of different heights,
//! pits between them, ledges in the air, critters walking their stretch (a dust bunny, a robot vacuum, a cucumber that hops) and fish. Landing on
//! a critter flattens it; touching it any other way costs a heart, and so does a pit. Three hearts, and one more for every hundred fish (six at
//! most). The score is how far she got, plus ten a fish (a golden one counts five) and fifteen a critter landed on. Now and then there is something
//! to pick up: catnip makes her big for a while (a critter then only makes her small again), a star makes her quicker and flattens every critter
//! she touches, and (seldom) a shark makes her one, who bites what is in front of her when X is pressed, or the view clicked. None of them saves
//! her from a pit. Further on there are more: a bat that swoops down into her way and up out of it, a llama that stands and spits
//! at her, and a burr that rolls, all spikes, which cannot be landed on (bitten, slashed or touched with a star, it goes). And more in the
//! way: things that fall from above where a mark on the ground says they will, ledges that crumble a moment after she lands on them, and,
//! in the pits of the cave, the city and the wasteland, a blob of what the pit is full of that leaps out of it again and again. (Akane, who can run in Peek's place once the dragon has been beaten, has a sword instead: X slashes at any time, and what is
//! right in front of her is gone. There are no stars for her, and where Peek would find a shark she finds a red katana, worn across her back,
//! which makes her slash reach far. At the dragon no bone lies in the arena: her sword sends its bones back, and
//! the two of them fight in the air, she flying up and down and it shooting at her from the right: flight.rs.)
//!
//! The land changes every 750 m: meadow, ice (she slides), desert (cactuses), a lava cave, a neon city and a wasteland, the Barrens, which
//! is the hardest of them (more pits, shorter ground to land on, more critters and quicker ones). At the far end of the Barrens the Bone
//! Dragon waits: one of the wasteland's giants, got up again, a wall of ribs on the right of the view that spits bones at her. A bone lies on
//! the ground where the fight starts: Peek picks it up, and X (or a click) swings it. A bone she hits flies back into the dragon's mouth, and
//! each one takes a twentieth of its life (Akane's has more of it: thirty-two hits). Beaten once, the run goes round again from the meadow with half as many critters again and no stars;
//! beaten a second time, the run is won, and the time it took is what is kept. A clock over the view says how long she has been playing.
//!
//! Everything is in tiles: x to the right, y up from the foot of the view, which is 18 wide and 10 high. Peek is said by the middle of her feet.

use std::collections::HashMap;

pub const VW: f32 = 18.0;
pub const TITLE: u8 = 0;
pub const PLAY: u8 = 1;
pub const PAUSED: u8 = 2;
pub const OVER: u8 = 3;
/// The dragon beaten the first time: the card that says so, until she goes on.
pub const VICTORY: u8 = 4;
/// And the second time: the run is won.
pub const WON: u8 = 5;
/// Akane's fight with the dragon: up in the air, both of them.
#[path = "flight.rs"]
pub mod flight;
pub use flight::Flight;
const START: f32 = 4.0; // where she stands at first
/// The dragon's arena: flat ground this long, and where in it the dragon stands (the view stops with the arena's start at its left edge).
const ARENA: i32 = 26;
const DRAGON_AT: f32 = 14.0;
/// How much of the arena, from its start, the dragon's fire does not reach: where she runs back to when the ground glows. (There are no ledges:
/// its spikes are to be jumped.)
pub const FIRE_SHORT: f32 = 2.1;
/// Typed on the title or while she plays: a run that starts just before the dragon (none of q, m, r, p: those keys do things of their own).
const PASSWORD: &str = "bones";
pub const DRAGON_HP: i32 = 20;
/// And in the air, where more of its bones can be sent back.
const FLYING_HP: i32 = 32;
/// Where its bones come out, from where it stands on the ground (the middle of its open mouth), and how close to it she can go (the tip of
/// its snout and jaw, on the ground, are there).
const MOUTH: (f32, f32) = (-2.6, 4.28);
pub const WALL: f32 = 6.6;
/// How a bone it spits falls: fast, so it is not easy to hit back.
pub const SHOT_G: f32 = 16.0;
/// Its spikes: how fast a wave of them runs along the ground, how far apart (seconds) the waves of a slam are, and how high and wide they
/// hurt (a full jump clears them; a short one does not).
const SPIKE_V: f32 = 6.5;
const SPIKE_GAP: f32 = 0.75;
const SPIKE_H: f32 = 1.6;
const SPIKE_W: f32 = 0.45;
/// Its fireballs: when (seconds into the attack) the first comes, how far apart they come, and how wide a pool of lava each leaves.
const FIRE_AT: f32 = 0.6;
const FIRE_GAP: f32 = 0.22;
const POOL_W: f32 = 1.2;
/// The least clear ground left between two pools (enough to stand in).
const POOL_GAP: f32 = 1.5;
/// How long a swing of the bone takes, and the part of it that hits.
pub const SWING_S: f32 = 0.34;
const SWING_HIT: f32 = 0.22;
/// Akane's sword swung at nothing: how long after the cut is over before she can swing again (a swing that meets something can be followed
/// at once). And under her blood moon, how many of the critters at its fullest carry a ward that her sword rings off.
const SWING_MISS: f32 = 0.55;
const WARDED: f32 = 0.35;
/// Akane's sword: how far past her and a critter's own widths a slash reaches, as it is (as far as the sword in her hands is seen to: its point is 1.9 tiles from her middle) and with the red katana she picks up
/// in place of the shark (far); and how far ahead of her a slash sends one of the dragon's bones back, the same two (Peek's bone: 2.3).
pub const SLASH_NEAR: f32 = 1.45;
pub const SLASH_FAR: f32 = 3.6;
const SLASH_BONE: (f32, f32) = (2.0, 4.4);
/// How long picking the bone up takes.
pub const GRAB_S: f32 = 0.6;
const HW: f32 = 0.3; // half her width, and her height
const PH: f32 = 1.25;
const GRAV: f32 = 46.0;
/// Out of a pit she comes back in a bubble: how long it floats before it bursts (a jump bursts it sooner, once it has floated a moment),
/// how high over the ground, and how fast it can be steered.
pub const BUBBLE_S: f32 = 1.4;
const BUBBLE_UP: f32 = 2.3;
const BUBBLE_V: f32 = 2.6;
const JUMP: f32 = 15.5;
/// The winged boots: how long they last, how hard the second jump is, and how long she goes head over heels in it.
const WINGS_S: f32 = 18.0;
const JUMP2: f32 = 14.0;
pub const SPIN_S: f32 = 0.42;
/// The dragon's breath: how long it draws it, how long the ground then burns, and how long it is spent afterwards (its head down, there to be hit).
pub const BREATH_IN: f32 = 1.5;
pub const BREATH_S: f32 = 1.5;
pub const SPENT_S: f32 = 2.4;
const MAXV: f32 = 7.5;
const BIG_S: f32 = 12.0; // how long catnip, a star and a shark last, in seconds
const STAR_S: f32 = 9.0;
const SHARK_S: f32 = 15.0;
const REGEN_S: f32 = 24.0; // how long a heart takes to come back
pub const SLOTS: usize = 8;
const FISH_HEART: i32 = 100;
const MAX_HEARTS: i32 = 6;
/// The critters: half as wide, as tall, and how fast each walks.
/// (1 a dust bunny, 2 a robot vacuum, 3 a cucumber that hops; 4 a bat that swoops, 5 a llama that stands and spits, 6 a burr that
/// rolls, all spikes: not to be landed on.)
const KIND: [(f32, f32, f32); 6] = [(0.38, 0.85, 1.3), (0.5, 0.5, 2.9), (0.34, 1.62, 0.0), (0.4, 0.55, 2.3), (0.5, 1.7, 0.0), (0.4, 0.78, 2.0)];
/// A bat: how high over its ground the middle of its swoop is, and how far up and down from that it goes (at its lowest it is in her way; at
/// its highest she runs under it).
const BAT_MID: f32 = 1.75;
const BAT_AMP: f32 = 1.05;
/// A llama: how often it spits, how far off it will spit at her from, and how its drops fall.
pub const SQUIRT_S: f32 = 2.6;
const SQUIRT_FAR: f32 = 9.0;
const DROP_G: f32 = 18.0;
/// What falls from above: how far ahead of her it is when it lets go, how long its mark is on the ground before it comes, and how fast it falls.
const FALL_NEAR: f32 = 7.8;
pub const FALL_WARN: f32 = 0.6;
const FALL_V: f32 = 18.0;
pub const FALL_FROM: f32 = 10.9;
/// A ledge that crumbles: how long it holds once stood on, and how long until there is one there again.
pub const CRUMBLE_S: f32 = 0.55;
pub const CRUMBLE_BACK: f32 = 3.6;
/// What leaps out of a pit: how long between leaps, how much of that it is in the air, and how high over the pit's rim it comes.
const LEAP_S: f32 = 2.5;
const LEAP_UP: f32 = 1.25;
const LEAP_H: f32 = 2.3;
pub const LAND_NAMES: [&str; 6] = ["MEADOW", "ICE", "DESERT", "LAVA CAVE", "NEON CITY", "THE BARRENS"];

/// What happened, for whoever draws and sounds it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    Got,
    Gold,
    Stomp,
    Hurt,
    Land,
    Jumped,
    /// A second jump, off nothing.
    Flew,
    Power,
    Healed,
    Chomp,
    Boom,
    /// Cut down by Akane's own sword, and by her red katana: no burst, only the trail of the swing (and the view shakes: more for the katana).
    Cut,
    BigCut,
    Boing,
    Bye,
    Save,
    /// The song of where she is should be playing (again, if it had ended).
    Music,
    Mute,
    /// (In the air: the view shakes, and no more.)
    Rumble,
    /// The dragon gets up out of the ground; is hit; slams the ground; falls to bits.
    Rise,
    DragonHit,
    Slam,
    Crumble,
    /// A bone hit back (at `hx`, `hy`), and one that broke on her.
    Crack,
    /// She picks up the bone; she swings it.
    Grab,
    Swing,
    /// The dragon beaten (the card's confetti).
    Victory,
    Snd(Snd),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Snd {
    Jump,
    /// Akane's own sword cuts something down.
    Cut,
    /// Her bubble bursts.
    Pop,
    Land,
    Fish(u32),
    Gold,
    Stomp,
    Hurt,
    Over,
    Start,
    Power,
    Star,
    Shrink,
    Heal,
    Boing,
    Bite,
    Boom,
    Shark,
    Mark,
    Wind,
    Roar,
    Spit,
    Swing,
    Crack,
    DragonHurt,
    Slam,
    Fire,
    Sizzle,
    Crumble,
    Fanfare,
    Grab,
    Squirt,
    Thud,
}

#[derive(Clone, Debug)]
pub struct Ground {
    pub id: u32,
    pub x: i32,
    pub w: i32,
    pub h: i32,
    pub b: u8,
    pub deco: bool,
    /// How high the ground beside it is (0: a pit).
    pub l: i32,
    pub r: i32,
    /// Where a pool of lava in it starts and how wide it is (under 0: two of them, that wide each; see world.rs).
    pub lx: f32,
    pub lw: f32,
}
#[derive(Clone, Debug)]
pub struct Plat {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    /// 1: one that slides, between a and b. 2: one that crumbles a moment after it is stood on (and is there again a while after).
    pub k: u8,
    pub a: f32,
    pub b: f32,
    spd: f32,
    ph: f32,
    /// (One that crumbles.) How long since it was first stood on: 0, never; past `CRUMBLE_S` it has fallen, and nothing stands on it.
    pub t: f32,
}
#[derive(Clone, Debug)]
pub struct Fish {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub g: bool,
}
#[derive(Clone, Debug)]
pub struct Foe {
    pub id: u32,
    pub k: u8,
    pub x: f32,
    pub y: f32,
    pub base: f32,
    pub dir: f32,
    lo: f32,
    hi: f32,
    t: f32,
    pub land: u8,
    pub dead: Option<f32>,
    pub gone: bool,
    caught: bool,
    /// How much quicker than its kind it is (the Barrens', and the second time round).
    fast: f32,
    /// Warded (some are, under Akane's blood moon): her sword rings off it, and it has to be jumped on (the red katana cuts through).
    pub ward: bool,
}

/// What the dragon throws: k 1 a bone in the air, 2 a bone rolling along the ground, 3 spikes of bone running along the ground (its slam:
/// not to be hit back, only jumped), 4 a bone she hit, flying back into its mouth, 5 a fireball (not to be hit back; where it comes down
/// it leaves a pool of lava).
#[derive(Clone, Debug)]
pub struct Shot {
    pub k: u8,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    /// How far round it has turned (degrees), and how long it has been out.
    pub turn: f32,
    spin: f32,
    pub age: f32,
}

/// A pool of lava where one of its fireballs came down: `w` wide about `x`, `t` seconds old, gone at `life`. It burns her feet.
#[derive(Clone, Debug)]
pub struct Pool {
    pub x: f32,
    pub w: f32,
    pub t: f32,
    pub life: f32,
}

/// The dragon's arena: from tile x to x2, flat, at height 2. `club`: where the bone lies, until she picks it up. `done`: the dragon is beaten.
#[derive(Clone, Debug)]
pub struct Arena {
    pub x: i32,
    pub x2: i32,
    pub club: Option<f32>,
    pub done: bool,
}

/// The Bone Dragon. `phase`: 0 under the ground, waiting for her; 1 rising; 2 fighting; 3 falling to bits; 4 a heap of bones.
#[derive(Clone, Debug)]
pub struct Dragon {
    /// Where it stands, on the ground (tiles).
    pub x: f32,
    pub hp: i32,
    pub max: i32,
    pub phase: u8,
    /// Seconds in this phase.
    pub t: f32,
    /// How far open its mouth is, and how high its claw is raised, 0 to 1.
    pub mouth: f32,
    pub claw: f32,
    /// Seconds since it was last hit.
    pub hurt: f32,
    /// The glow in its throat before and while it spits fire (0 to 1).
    pub charge: f32,
    /// What it is doing: 0 nothing (waiting `cool`), 1 spitting `n` bones, 2 raising its claw to slam the ground (`n` times), 3 breathing
    /// fireballs (`n` of them), 4 roaring (it shakes bones down from above), 5 breathing fire along the ground, 6 spent; and for how long.
    pub act: u8,
    pub act_t: f32,
    n: u8,
    fired: u8,
    cool: f32,
    last: u8,
    /// (Spent, its head down: this swing of hers has hit it already; and she has been told of it.)
    struck: bool,
    since: u8,
    told: bool,
}
impl Dragon {
    /// How worn down it is: 1 hardly, 2 a third of its life gone, 3 two thirds.
    pub fn worn(&self) -> i32 {
        if self.hp * 20 > 13 * self.max { 1 } else if self.hp * 20 > 6 * self.max { 2 } else { 3 }
    }
}

#[derive(Clone, Debug)]
pub struct Item {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub k: u8,
}
/// On the ground at y: k 1 a pool of lava from x, w wide; 2 a sprinkler at x; 3 a cushion at x; 4 a cactus at x; 5 something that falls
/// from above onto x when she comes near (a mark on the ground says where, a moment before); 6 something that leaps out of the pit at x,
/// again and again (y: the pit's rim).
#[derive(Clone, Debug)]
pub struct Haz {
    pub id: u32,
    pub k: u8,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub b: u8,
    /// (What falls.) How long since it let go (under 0: it has not), how high it is now, and how long since it broke on the ground (0: it has not).
    pub t: f32,
    pub fy: f32,
    pub broke: f32,
}

/// A drop of what a llama spits, in the air; and where one came down (`age` seconds ago), for whoever draws its splash.
#[derive(Clone, Debug)]
pub struct Drop {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
}
#[derive(Clone, Debug)]
pub struct Splash {
    pub x: f32,
    pub y: f32,
    pub age: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Peek {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub dir: f32,
    pub on: bool,
    coy: f32,
    buf: f32,
    /// Down was pressed a moment ago; and the ledge she is dropping through, until she is under it.
    low: f32,
    through: Option<u32>,
    rising: bool,
    /// Thrown back by what leaps out of a pit: the fall into that pit costs no second heart.
    spared: bool,
    pub inv: f32,
    pub big: f32,
    pub star: f32,
    pub shark: f32,
    pub bite: f32,
    bite_cd: f32,
    pub chomp: f32,
    pub step: f32,
    safe_x: f32,
    safe_y: f32,
    /// In a bubble, out of a pit: how long it still floats (0: she is not in one), how high its middle floats, and how long ago the last
    /// one burst (for whoever draws that).
    pub bubble: f32,
    float_y: f32,
    pub burst: f32,
    prev_y: f32,
    ride: Option<u32>,
    /// She has the dragon's bone to swing; how long since she last swung it (a swing lasts SWING_S); how long until she can again; how long
    /// picking it up still takes (she stands still meanwhile).
    pub club: bool,
    pub swing: f32,
    swing_cd: f32,
    /// Akane's: this swing is still to be judged; it has met something; it has rung off a ward.
    swing_live: bool,
    swing_met: bool,
    swing_rang: bool,
    pub grab: f32,
    /// Winged boots: how long they last; whether the jump in the air is still to be had; how long she still goes head over heels in it.
    pub wings: f32,
    air: bool,
    pub spin: f32,
    pub hurt: f32, // just hit: how much longer she reels
}

/// The keys held, and a game controller.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hands {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    /// Held: space, Up or W (what makes a bounce off a critter a high one).
    pub high: bool,
    /// Held: down (in the air it takes her down).
    pub down: bool,
    pub pad: Option<Pad>,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Pad {
    pub lx: f32,
    /// (The stick up, or down, and the cross's up.)
    pub ly: f32,
    pub up: bool,
    pub left: bool,
    pub right: bool,
    pub a: bool,
    pub x: bool,
    pub down: bool,
    pub start: bool,
}

pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed | 1)
    }
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
    /// 0 to 1, never 1.
    pub fn f(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
    /// A whole number from a to b, both among them.
    pub fn i(&mut self, a: i32, b: i32) -> i32 {
        if b <= a {
            return a;
        }
        a + (self.next() >> 33) as i32 % (b - a + 1)
    }
}

pub struct Game {
    pub state: u8,
    cols: HashMap<i32, i32>, // the height of the ground at each tile (0: a pit)
    pub ground: Vec<Ground>,
    pub plats: Vec<Plat>,
    pub fish: Vec<Fish>,
    pub foes: Vec<Foe>,
    pub items: Vec<Item>,
    pub haz: Vec<Haz>,
    pub drops: Vec<Drop>,
    pub splashes: Vec<Splash>,
    next_item: f32,
    pub clock: f32, // seconds played
    zone: f32,      // how long each land is
    skip: i32,      // lands skipped in this run
    land0: i32,     // the land the run starts in (a test's)
    pub bio: u8,
    pub regen: f32, // the next heart on its way back, 0 to 1
    gen_x: i32,
    gen_h: i32,
    last_pit: bool,
    /// The last stretch was one drawn by hand; which of its land's.
    last_set: bool,
    set_n: usize,
    uid: u32,
    pub cam: f32,
    pub p: Peek,
    pub hearts: i32,
    pub max_hearts: i32,
    pub fish_n: i32,
    stomps: i32,
    far: f32,
    pub best: i32,
    streak: u32,
    streak_t: f32,
    pub pop: String,
    pub pop_t: f32,
    pub muted: bool,
    pub demo: bool,
    still: bool,
    pub easy: bool,
    /// Who runs: 0 Peek, 1 Akane, the oni (hers to choose on the title once the dragon has been beaten: `unlocked`). They run and jump alike;
    /// what differs is her sword, what she picks up, her blood moon and her fight with the dragon.
    pub who: u8,
    pub unlocked: bool,
    /// Akane's streak: how many critters she has cut down one after another without being hurt (each is worth more than the last).
    pub combo: u32,
    /// The dragon was beaten for the first time just now: the card that says it is beaten says who is waiting on the title.
    pub new_who: bool,
    pad_a: bool,
    pad_x: bool,
    pad_down: bool,
    pad_start: bool,
    typed: String,
    /// The run was started with the password (straight to the dragon): its score and time are not kept as bests.
    cheat: bool,
    /// The password was typed: the next run, and runs started over from it, start at the dragon.
    warp: bool,
    pub nite: f32,
    /// The desert's wind, 0 to 1: now and then it blows against her for a couple of seconds, full of sand, and she is slower into it.
    pub wind: f32,
    gust: f32,    // how long this gust still blows
    gust_in: f32, // and how long until the next
    pub newbest: bool,
    /// This run's score was the best yet, and is kept already, though the run goes on.
    kept: bool,
    pub final_text: String,
    pub bid: u32,
    /// Where the last fish was eaten, and the last critter landed on.
    pub gx: f32,
    pub gy: f32,
    /// What was last cut down or bitten: 1 by Akane's own sword, 2 by her red katana (the trail of the swing shows, bigger for the
    /// katana), 0 bitten by a shark (the great flash, and a word).
    pub cut: u8,
    pub sx: f32,
    pub sy: f32,
    pub events: Vec<Ev>,
    rng: Rng,
    /// Which time round the lands she is on (1, then 2 once the dragon is beaten), and the tile her lands are counted from this time round.
    pub lap: u8,
    org: f32,
    pub arena: Option<Arena>,
    pub dragon: Option<Dragon>,
    /// The two of them in the air (Akane's fight), from when it bursts out of the ground until it is in pieces and she is down again.
    pub fly: Option<Flight>,
    /// Up or down, as she is told (1 to -1): what steers her in the air.
    lift: f32,
    pub shots: Vec<Shot>,
    /// Lava where its fireballs came down.
    pub pools: Vec<Pool>,
    /// Points that are not how far she got, fish or critters: a hit on the dragon, and beating it.
    bonus: i32,
    /// Where the last bone was hit back, or broke; and where the bone she picked up lay.
    pub hx: f32,
    pub hy: f32,
    /// And where the dragon was last hit.
    pub dhx: f32,
    pub dhy: f32,
    pub club_from: f32,
    /// The fastest the run has ever been won in (seconds; 0: never), and whether this one was it.
    pub best_time: f32,
    pub newbest_time: bool,
    /// How long the card over the view has been up (the demo waves the victory card away after a while).
    card_t: f32,
}

/// A time as the clock over the view shows it: minutes, seconds and tenths.
pub fn clock_text(s: f32) -> String {
    let t = (s.max(0.0) * 10.0).floor() as i64;
    format!("{}:{:02}.{}", t / 600, (t / 10) % 60, t % 10)
}

pub fn commas(n: i32) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    if n < 0 {
        out.insert(0, '-');
    }
    out
}
fn approach(v: f32, to: f32, by: f32) -> f32 {
    if v < to {
        (v + by).min(to)
    } else {
        (v - by).max(to)
    }
}
fn fl(x: f32) -> i32 {
    x.floor() as i32
}

impl Game {
    pub fn new(seed: u64) -> Game {
        let mut g = Game {
            state: TITLE, cols: HashMap::new(), ground: vec![], plats: vec![], fish: vec![], foes: vec![], items: vec![], haz: vec![], drops: vec![], splashes: vec![], next_item: 0.0,
            clock: 0.0, zone: 750.0, skip: 0, land0: 0, bio: 0, regen: 0.0, gen_x: 0, gen_h: 2, last_pit: true, last_set: false, set_n: 99, uid: 0, cam: 0.0, p: Peek::default(),
            hearts: 3, max_hearts: 3, fish_n: 0, stomps: 0, far: START, best: 0, streak: 0, streak_t: 0.0, pop: String::new(), pop_t: 9.0, muted: false,
            demo: false, still: false, easy: false, who: 0, unlocked: false, combo: 0, new_who: false, pad_a: false, pad_x: false, pad_down: false, pad_start: false, typed: String::new(), cheat: false, warp: false, nite: 0.0, wind: 0.0, gust: 0.0, gust_in: 3.0, newbest: false, kept: false,
            final_text: String::new(), bid: 0, gx: 0.0, gy: 0.0, cut: 0, sx: 0.0, sy: 0.0, events: vec![], rng: Rng::new(seed),
            lap: 1, org: START, arena: None, dragon: None, fly: None, lift: 0.0, shots: vec![], pools: vec![], bonus: 0, hx: 0.0, hy: 0.0, dhx: 0.0, dhy: 0.0, club_from: 0.0, best_time: 0.0, newbest_time: false, card_t: 0.0,
        };
        g.new_world(None);
        g
    }

    fn snd(&mut self, s: Snd) {
        self.events.push(Ev::Snd(s));
    }
    fn emit(&mut self, e: Ev) {
        self.events.push(e);
    }

    /// Which length of this time round a tile is in: 0 the meadow … 5 and 6 the wasteland (two lengths long), 7 and on past it (the dragon).
    fn lapn(&self, x: f32) -> i32 {
        fl((x - self.org).max(0.0) / self.zone) + self.land0 + self.skip
    }

    /// The land at a tile: 0 meadow, 1 ice, 2 desert, 3 the lava cave, 4 the neon city, 5 the wasteland (and the dragon's arena at its end;
    /// and, the second time round, what is left of it behind her).
    pub fn biome(&self, x: f32) -> u8 {
        if self.arena.as_ref().is_some_and(|a| x >= a.x as f32 && x < a.x2 as f32) || (self.lap > 1 && x < self.org) {
            return 5;
        }
        self.lapn(x).min(5) as u8
    }

    /// The dragon's arena, while the dragon in it is not beaten.
    fn fighting(&self) -> Option<&Arena> {
        self.arena.as_ref().filter(|a| !a.done)
    }

    pub fn score(&self) -> i32 {
        fl(self.far - START) + 10 * self.fish_n + 15 * self.stomps + self.bonus
    }
    pub fn dist(&self) -> i32 {
        fl(self.far - START)
    }

    fn shout(&mut self, words: impl Into<String>) {
        self.pop = words.into();
        self.pop_t = 0.0;
    }

    /// Half her width and her height: more of both while she is big.
    fn size(&self) -> (f32, f32) {
        if self.p.big > 0.0 {
            (0.42, 1.85)
        } else {
            (HW, PH)
        }
    }

    // ── the level, made as she goes ──
    fn next_id(&mut self) -> u32 {
        self.uid += 1;
        self.uid
    }

    /// The top of the ground at a tile; a pit has none. (Behind what is remembered, a wall.)
    fn top(&self, c: i32) -> f32 {
        match self.cols.get(&c) {
            None => {
                if c < self.gen_x {
                    99.0
                } else {
                    self.gen_h as f32
                }
            }
            Some(0) => -100.0,
            Some(h) => *h as f32,
        }
    }

    /// The ground under `x`, for a shadow to lie on: none over a pit.
    pub fn floor(&self, x: f32) -> Option<f32> {
        self.cols.get(&fl(x)).filter(|h| **h > 0).map(|h| *h as f32)
    }

    /// A fish, unless it would lie on a ledge or in the ground.
    fn add_fish(&mut self, x: f32, y: f32, g: bool) {
        for l in &self.plats {
            if x > l.x - 0.6 && x < l.x + l.w + 0.6 && y > l.y - 1.0 && y < l.y + 0.45 {
                return;
            }
        }
        for c in [fl(x - 0.45), fl(x + 0.45)] {
            if let Some(h) = self.cols.get(&c) {
                if *h as f32 > y - 0.5 {
                    return;
                }
            }
        }
        let id = self.next_id();
        self.fish.push(Fish { id, x, y, g });
    }

    /// What a bubble holds: catnip most often, a star less, a shark seldom. (The second time round there are no stars.)
    fn pick_item(&mut self) -> u8 {
        let r = self.rng.f();
        // (nor are there any for Akane: she has her sword)
        if self.lap > 1 || self.who == 1 {
            return if r < 0.42 { 1 } else if r < 0.75 { 4 } else { 3 };
        }
        if r < 0.36 {
            1
        } else if r < 0.62 {
            4
        } else if r < 0.86 {
            2
        } else {
            3
        }
    }

    fn add_ground(&mut self, len: i32, h: i32) -> i32 {
        let x = self.gen_x;
        // how high the ground beside it is (0: a pit): a side that is in the air is drawn differently
        let mut l = 0;
        if let Some(prev) = self.ground.last_mut() {
            if prev.x + prev.w == x {
                prev.r = h;
                l = prev.h;
            }
        }
        let id = self.next_id();
        let b = self.biome(x as f32);
        self.ground.push(Ground { id, x, w: len, h, b, deco: true, l, r: 0, lx: 0.0, lw: 0.0 });
        for c in x..x + len {
            self.cols.insert(c, h);
        }
        self.gen_x = x + len;
        self.gen_h = h;
        x
    }

    fn plat(&mut self, x: f32, y: f32, w: f32) {
        let id = self.next_id();
        self.plats.push(Plat { id, x, y, w, k: 0, a: 0.0, b: 0.0, spd: 0.0, ph: 0.0, t: 0.0 });
    }
    /// A ledge that crumbles a moment after she lands on it.
    fn crumbler(&mut self, x: f32, y: f32, w: f32) {
        let id = self.next_id();
        self.plats.push(Plat { id, x, y, w, k: 2, a: 0.0, b: 0.0, spd: 0.0, ph: 0.0, t: 0.0 });
    }
    fn slider(&mut self, x: f32, y: f32, w: f32, a: f32, b: f32, spd: f32) {
        let id = self.next_id();
        let ph = self.rng.f() * 6.0;
        self.plats.push(Plat { id, x, y, w, k: 1, a, b, spd, ph, t: 0.0 });
    }
    fn foe(&mut self, k: u8, x: f32, h: f32, dir: f32, lo: f32, hi: f32, land: u8) {
        let id = self.next_id();
        let t = self.rng.f() * 3.0;
        // (the Barrens' are quicker, and every one is the second time round)
        let fast = if land == 5 { 1.3 } else { 1.0 } * if self.lap > 1 { 1.15 } else { 1.0 } * (1.0 + 0.2 * self.moon_at(x));
        let m = self.moon_at(x);
        // (never a burr: it cannot be jumped on, so a ward on it would leave no way past but over)
        let ward = m > 0.12 && self.rng.f() < WARDED * m && k != 6;
        self.foes.push(Foe { id, k, x, y: h, base: h, dir, lo, hi, t, land, dead: None, gone: false, caught: false, fast, ward });
    }

    fn dragon_life(&self) -> i32 {
        if self.who == 1 { FLYING_HP } else { DRAGON_HP }
    }

    /// The dragon's arena, from where the level has got to: flat ground, the bone lying near its start, and the dragon under the ground.
    fn build_arena(&mut self) {
        let x = self.gen_x;
        // (no bone lies there for Akane: she has her sword)
        self.arena = Some(Arena { x, x2: x + ARENA, club: (self.who == 0).then_some(x as f32 + 4.5), done: false });
        self.add_ground(ARENA, 2);
        self.last_pit = false;
        self.dragon = Some(Dragon { x: x as f32 + DRAGON_AT, hp: self.dragon_life(), max: self.dragon_life(), phase: 0, t: 0.0, mouth: 0.0, claw: 0.0, hurt: 9.0, charge: 0.0, act: 0, act_t: 0.0, n: 0, fired: 0, cool: 1.4, last: 0, struck: false, since: 0, told: false });
    }
    fn hazard(&mut self, k: u8, x: f32, y: f32, w: f32) {
        let id = self.next_id();
        let b = self.biome(x);
        self.haz.push(Haz { id, k, x, y, w, b, t: -1.0, fy: FALL_FROM, broke: 0.0 });
    }

    /// One more piece: a pit and the stretch to land on, or a stretch a step up or down with something on it. It gets harder the further she is:
    /// wider pits, more critters, and the quick ones among them.
    fn piece(&mut self) {
        // past the end of the Barrens: the dragon
        if self.lapn(self.gen_x as f32) >= 7 && self.fighting().is_none() {
            return self.build_arena();
        }
        // now and then one drawn by hand
        if self.gen_x as f32 > START + 22.0 && !self.last_set && self.rng.f() < if self.biome(self.gen_x as f32) == 0 { 0.42 } else { 0.28 } {
            self.last_set = true;
            return self.set_piece();
        }
        self.last_set = false;
        // the second time round there are half as many critters again
        // (and under Akane's blood moon up to as many again as that, on top of it)
        let more: f32 = if self.lap > 1 { 1.5 } else { 1.0 } * (1.0 + 0.6 * self.moon_at(self.gen_x as f32));
        let t = ((self.gen_x as f32 - START) / 420.0).clamp(0.0, 1.0);
        let mut h = self.gen_h;
        // the cave is the hard one: a pit (of lava) half the time and never a narrow one, a wide one nearly as often as not, shorter ground to land
        // on, bigger steps, and lava on most of what ground there is
        let land = self.biome(self.gen_x as f32);
        let cave = land == 3;
        // (the meadow is open ground: next to no ledges in it, and so no pit that needs one to cross)
        let meadow = land == 0;
        // the city has more ledges that slide; the wasteland wider pits and more critters
        let (city, waste) = (land == 4, land == 5);
        // (the wasteland is mostly pits, and long ones: four wide, as far as she can jump with room to spare)
        let pit_p = if cave { 0.5 } else if waste { 0.85 } else if city { 0.4 } else { 0.26 + 0.12 * t };
        if !self.last_pit && self.rng.f() < pit_p {
            let mut w = if waste {
                if self.rng.f() < 0.75 { 4 } else { 3 }
            } else if cave {
                self.rng.i(3, 4)
            } else {
                self.rng.i(2, if t > 0.45 { 4 } else { 3 })
            };
            let x = self.gen_x;
            let xf = x as f32;
            let hf = h as f32;
            // now and then one too wide to jump, and a ledge that slides from one side to the other; in the cave, as often two narrow ledges that
            // stay where they are, each a little higher than the last
            let wide = !meadow && xf > START + 45.0 && self.rng.f() < if cave { 0.45 } else if city { 0.6 } else if waste { 0.42 } else { 0.3 };
            let stones = wide && cave && self.rng.f() < 0.5;
            if wide {
                w = if stones { 7 } else { self.rng.i(6, 7) };
            }
            for c in x..x + w {
                self.cols.insert(c, 0);
            }
            self.gen_x = x + w;
            self.last_pit = true;
            if stones {
                for i in 0..2 {
                    let fi = i as f32;
                    self.plat(xf + 1.6 + fi * 2.7, hf + 0.5 + fi * 0.5, 1.2);
                    let g = i == 1 && self.rng.f() < 0.25;
                    self.add_fish(xf + 2.2 + fi * 2.7, hf + 1.3 + fi * 0.5, g);
                }
                let (len, step) = (self.rng.i(4, 6), self.rng.i(-1, 1));
                self.add_ground(len, (h + step).clamp(1, 4));
                return;
            }
            if wide && !cave && xf > START + 90.0 && self.rng.f() < if land == 1 || waste { 0.5 } else { 0.3 } {
                // or two ledges that crumble: each holds a moment, long enough to jump on from
                let w = w as f32;
                self.crumbler(xf + 0.9, hf, 1.7);
                self.crumbler(xf + w - 2.9, hf + 0.3, 1.7);
                self.add_fish(xf + 1.75, hf + 1.2, false);
                let gold = self.rng.f() < 0.25;
                self.add_fish(xf + w - 2.05, hf + 1.5, gold);
                let len = self.rng.i(4, 7);
                self.add_ground(len, h);
                return;
            }
            if wide {
                let lw = if cave { 1.6 } else { 2.0 };
                let spd = (1.1 + 0.5 * t) * if cave || city || waste { 1.3 } else { 1.0 };
                self.slider(xf + 0.3, hf, lw, xf + 0.3, xf + w as f32 - 0.3, spd);
                let len = if cave { self.rng.i(4, 6) } else { self.rng.i(4, 7) };
                self.add_ground(len, h);
                return;
            }
            if city && self.rng.f() < 0.6 {
                // the city: a ledge hanging over the pit, a jump up from either side, fish on it
                let lw = (w - 1).min(2);
                let lx = xf + (w - lw) as f32 / 2.0;
                self.plat(lx, hf + 2.1, lw as f32);
                for i in 0..lw {
                    self.add_fish(lx + 0.5 + i as f32, hf + 2.8, false);
                }
            } else if (cave || city || waste) && xf > START + 30.0 && self.rng.f() < if cave { 0.4 } else if city { 0.45 } else { 0.22 } {
                // something leaps out of the pit, again and again: the jump over it is to be timed
                self.hazard(6, xf + w as f32 / 2.0, hf, 0.0);
            } else if self.rng.f() < 0.65 {
                for i in -1..=1 {
                    self.add_fish(xf + w as f32 / 2.0 + i as f32 * 1.4, hf + 2.5 - 0.6 * (i as f32).abs(), false);
                }
            }
            if waste {
                // a long jump lands level or lower, never higher, on a short stretch; and often something waits at the far end of where she
                // lands (a dead cactus, if not a critter)
                let step = if w == 4 { self.rng.i(-1, 0) } else { self.rng.i(0, 1) };
                let nh = (h + step).clamp(1, 4);
                let len = self.rng.i(3, 6);
                let gx = self.add_ground(len, nh) as f32;
                let lf = len as f32;
                if len >= 5 && self.rng.f() < (0.6 * more).min(0.9) {
                    let r = self.rng.f();
                    let k = if r < 0.3 { 3 } else if r < 0.48 { 4 } else if r < 0.62 { 6 } else { 1 };
                    self.foe(k, gx + lf - 1.5, nh as f32, -1.0, gx + lf - 2.6, gx + lf - 0.7, 5);
                } else if len >= 6 && self.rng.f() < 0.4 {
                    self.hazard(4, gx + (lf / 2.0).floor() + 0.5, nh as f32, 0.0);
                }
                return;
            }
            let len = if cave { self.rng.i(4, 6) } else { self.rng.i(4, 7) };
            let step = self.rng.i(-1, 1);
            self.add_ground(len, (h + step).clamp(1, 4));
            return;
        }
        self.last_pit = false;
        let mut step = self.rng.i(-1, 1);
        if (t > 0.3 && self.rng.f() < 0.25) || (cave && self.rng.f() < 0.4) {
            step *= 2;
        }
        h = (h + step).clamp(1, 4);
        let len = if cave { self.rng.i(4, 7) } else { self.rng.i(4, 9) };
        let x = self.add_ground(len, h);
        let (xf, hf, lf) = (x as f32, h as f32, len as f32);
        let gi = self.ground.len() - 1;
        if xf < START + 10.0 {
            return;
        }
        // (the city is full of robot vacuums: one on nearly every stretch, two on a long one, each keeping to its own half)
        let foe = (city && self.rng.f() < (0.9 * more).min(0.97)) || self.rng.f() < ((0.34 + 0.42 * t) * if cave { 0.85 } else { 1.0 } + if waste { 0.35 } else { 0.0 }) * more;
        if foe {
            // each land has its own: the meadow dust bunnies and cucumbers; the ice those and burrs; the desert all of those, cucumbers most
            // of all, with vultures and llamas; the cave nothing but bats, and many; the city nothing but robot vacuums; the wasteland
            // dust bunnies, cucumbers, burrs and vultures. (The meadow's cucumbers come a little way in.)
            let r = self.rng.f();
            let k = match land {
                0 if xf > START + 40.0 && r < 0.3 + 0.12 * t => 3,
                0 => 1,
                1 if r < 0.2 => 6,
                1 if r < 0.55 => 3,
                1 => 1,
                2 if r < 0.38 => 3,
                2 if r < 0.54 => 4,
                2 if r < 0.69 => 5,
                2 if r < 0.84 => 6,
                2 => 1,
                3 => 4,
                4 => 2,
                _ if r < 0.25 => 4,
                _ if r < 0.47 => 6,
                _ if r < 0.72 => 3,
                _ => 1,
            };
            let mut span = lf;
            // (a long stretch in the Barrens, or the second time round, has two as well)
            if ((city && k == 2) || ((waste || self.lap > 1) && self.rng.f() < 0.5 * more)) && len >= 7 {
                let mid = xf + lf / 2.0;
                let ex = mid + 1.0 + self.rng.f() * (lf / 2.0 - 2.0);
                let k2 = if !city && !cave && self.rng.f() < 0.3 { 3 } else { k };
                self.foe(k2, ex, hf, 1.0, mid + 0.3, xf + lf - 0.7, land);
                span = lf / 2.0 + 0.4; // (the first keeps to the near half)
            }
            let ex = xf + 1.2 + self.rng.f() * (span - 2.4);
            self.foe(k, ex, hf, -1.0, xf + 0.7, xf + span - 0.7, land);
        }
        let mut r = self.rng.f();
        // or, in the cave, rock that falls from above as she comes: one, two or three in a row, a mark on the ground where each will land
        let falls = cave && !foe && len >= 6 && xf > START + 35.0 && self.rng.f() < 0.3 + 0.08 * t;
        if falls {
            let n = self.rng.i(1, ((len - 3) / 2).min(3));
            let from = xf + 2.5 + self.rng.i(0, (len - 4 - 2 * n).max(0)) as f32;
            for i in 0..n {
                self.hazard(5, from + i as f32 * 2.0, hf, 0.0);
            }
        }
        // or something on the ground in the way: a pool of lava, a sprinkler (two on a long stretch), or a cushion with fish high over it
        if falls {
        } else if cave {
            // the cave: a pool of lava on most stretches, two with a tile and a half between them on a long one
            if !foe && len >= 5 && self.rng.f() < 0.8 {
                if len >= 7 {
                    for i in 0..2 {
                        self.hazard(1, xf + 1.2 + i as f32 * 3.1, hf, 1.6);
                    }
                    self.ground[gi].lx = 1.2;
                    self.ground[gi].lw = -1.6; // (two: see world.rs)
                } else {
                    let w = 1.6 + self.rng.f() * 0.9;
                    let lx = 1.3 + self.rng.f() * (lf - 2.6 - w);
                    self.hazard(1, xf + lx, hf, w);
                    self.ground[gi].lx = lx;
                    self.ground[gi].lw = w;
                }
                self.ground[gi].deco = false;
            }
        } else if !foe && len >= 5 && xf > START + 18.0 && self.rng.f() < 0.36 + 0.2 * t + if waste { 0.3 } else { 0.0 } {
            let k = self.rng.f();
            if k < 0.4 && (self.biome(xf) == 2 || waste) {
                // the desert has a cactus where the others have lava (and the wasteland a dead one)
                let cx = xf + self.rng.i(2, len - 3) as f32 + 0.5;
                self.hazard(4, cx, hf, 0.0);
            } else if k < 0.4 && land != 0 {
                // (never in the meadow: it gets a sprinkler or a cushion instead)
                let w = 1.6 + self.rng.f() * 0.9;
                let lx = 1.3 + self.rng.f() * (lf - 2.6 - w);
                self.hazard(1, xf + lx, hf, w);
                // (over the ice it is a bed of icicles standing on the ground, not a pool let into it)
                if land != 1 {
                    self.ground[gi].lx = lx;
                    self.ground[gi].lw = w;
                }
                self.ground[gi].deco = false; // nothing grows beside lava
            } else if k < 0.75 || xf < START + 50.0 {
                let sx = xf + self.rng.i(2, len - 3) as f32 + 0.5;
                self.hazard(2, sx, hf, 0.0);
                if len >= 8 && sx + 3.0 < xf + lf - 2.0 {
                    self.hazard(2, sx + 3.0, hf, 0.0);
                }
            } else {
                let cx = xf + self.rng.i(2, len - 3) as f32 + 0.5;
                self.hazard(3, cx, hf, 0.0);
                for i in 0..3 {
                    let g = i == 2 && self.rng.f() < 0.3;
                    self.add_fish(cx, hf + 3.3 + i as f32 * 1.05, g);
                }
                r = 1.0;
            }
        }
        let ledge = r < if meadow { 0.03 } else if city { 0.6 } else { 0.22 } && len >= 5;
        // the city is built upwards: most of its ledges have a second one over them, a jump higher and further on, and half of those slide
        let upper = ledge && city && h <= 3 && len >= 6 && self.rng.f() < 0.7;
        // something to pick up, now and then: over the ground, or over the ledge if there is one
        if xf > START + 30.0 && xf > self.next_item {
            // (fewer in the Barrens)
            self.next_item = xf + if waste { self.rng.i(75, 115) } else { self.rng.i(45, 80) } as f32;
            let id = self.next_id();
            let ix = xf + self.rng.i(1, len - 2) as f32 + 0.5;
            let k = self.pick_item();
            self.items.push(Item { id, x: ix, y: hf + if upper { 6.2 } else if ledge { 4.2 } else { 1.9 }, k });
        }
        if ledge {
            let w = if upper { self.rng.i(2, 3) } else { self.rng.i(2, 4) };
            let lx = if upper { x + 1 } else { x + self.rng.i(1, len - w) } as f32;
            let wf = w as f32;
            if upper {
                let uw = 2.0;
                let ux = (lx + wf + self.rng.i(0, 1) as f32).min(xf + lf - uw);
                let uy = hf + 4.2;
                if self.rng.f() < 0.5 && xf + lf - 0.5 - (ux - 0.5) > uw + 1.5 {
                    self.slider(ux, uy, uw, ux - 0.5, xf + lf - 0.5, 1.2);
                } else {
                    self.plat(ux, uy, uw);
                    for i in 0..2 {
                        let g = i == 1 && self.rng.f() < 0.3;
                        self.add_fish(ux + 0.5 + i as f32, uy + 0.7, g);
                    }
                }
            }
            // (some of them crumble: more over the ice, in the cave and in the wasteland)
            if !upper && xf > START + 60.0 && self.rng.f() < if land == 1 || cave || waste { 0.3 } else { 0.12 } {
                self.crumbler(lx, hf + 2.1, wf);
            } else {
                self.plat(lx, hf + 2.1, wf);
            }
            let gold = self.rng.f() < 0.14;
            let n = if w >= 4 { 3 } else { 2 };
            let gap = (wf - 1.0) / (n - 1) as f32;
            for i in 0..n {
                self.add_fish(lx + 0.5 + i as f32 * gap, hf + 2.1 + 0.7, gold && i == n - 1);
            }
        } else if r < 0.7 {
            let n = self.rng.i(2, 4).min(fl((lf - 1.4) / 1.5) + 1);
            let fx = xf + (lf - (n - 1) as f32 * 1.5) / 2.0;
            for i in 0..n {
                self.add_fish(fx + i as f32 * 1.5, hf + 0.75, false);
            }
        }
    }

    /// One of the stretches drawn by hand (pieces.rs), for the land she is in: not the one before it again.
    fn set_piece(&mut self) {
        let land = self.biome(self.gen_x as f32) as usize;
        let all = crate::pieces::PIECES[land];
        let mut n = self.rng.i(0, all.len() as i32 - 1) as usize;
        if n == self.set_n {
            n = (n + 1) % all.len();
        }
        self.set_n = n;
        self.lay(all[n], land as u8);
    }

    /// A stretch laid from its picture.
    fn lay(&mut self, rows: &[&str], land: u8) {
        let x0 = self.gen_x;
        let high = rows.len();
        let wide = rows.iter().map(|r| r.trim_end().len()).max().unwrap_or(0);
        let at = |c: usize, y: usize| rows[high - 1 - y].as_bytes().get(c).copied().unwrap_or(b' ');
        // the ground, a run of columns of one height at a time
        let tops: Vec<i32> = (0..wide).map(|c| (0..high).take_while(|y| at(c, *y) == b'#').count() as i32).collect();
        let mut c = 0;
        while c < wide {
            let n = tops[c..].iter().take_while(|h| **h == tops[c]).count();
            if tops[c] == 0 {
                for p in 0..n as i32 {
                    self.cols.insert(self.gen_x + p, 0);
                }
                self.gen_x += n as i32;
            } else {
                self.add_ground(n as i32, tops[c]);
            }
            c += n;
        }
        self.gen_h = 2;
        self.last_pit = tops.last() == Some(&0);
        let ground = |c: usize| tops[c] as f32;
        //  the ledges first (a fish is not laid in one), then the rest
        for y in 0..high {
            let mut c = 0;
            while c < wide {
                let k = at(c, y);
                let n = (c..wide).take_while(|i| at(*i, y) == k).count();
                let (x, w, yf) = ((x0 + c as i32) as f32, n as f32, y as f32);
                match k {
                    b'=' => self.plat(x, yf, w),
                    b'~' => self.crumbler(x, yf, w),
                    b'>' => self.slider(x, yf, 2.6, x, x + w, 1.0),
                    b'L' => {
                        let h = ground(c);
                        self.hazard(1, x + 0.1, h, w - 0.2);
                        //  (let into the ground, but over the ice, where it stands on it)
                        if land != 1 {
                            if let Some(g) = self.ground.iter_mut().rev().find(|g| (g.x as f32) <= x && (g.x + g.w) as f32 > x) {
                                g.lx = x + 0.1 - g.x as f32;
                                g.lw = w - 0.2;
                                g.deco = false;
                            }
                        }
                    }
                    _ => {}
                }
                c += n;
            }
        }
        for y in 0..high {
            for c in 0..wide {
                let (x, yf) = ((x0 + c as i32) as f32 + 0.5, y as f32);
                match at(c, y) {
                    b'o' => self.add_fish(x, yf + 0.55, false),
                    b'G' => self.add_fish(x, yf + 0.55, true),
                    b'^' => self.hazard(3, x, ground(c), 0.0),
                    b'!' => self.hazard(4, x, ground(c), 0.0),
                    b'w' => self.hazard(2, x, ground(c), 0.0),
                    b'd' => self.hazard(5, x, ground(c), 0.0),
                    b'j' => {
                        let rim = (0..c).rev().map(|i| tops[i]).find(|h| *h > 0).unwrap_or(2);
                        self.hazard(6, x, rim as f32, 0.0);
                    }
                    b'*' if x > self.next_item - 25.0 => {
                        self.next_item = x + self.rng.i(45, 80) as f32;
                        let id = self.next_id();
                        let k = self.pick_item();
                        self.items.push(Item { id, x, y: yf + 0.6, k });
                    }
                    k @ b'1'..=b'6' => {
                        //  (it keeps to the ground it is on, a little in from its ends)
                        let h = tops[c].max(1);
                        let lo = (0..=c).rev().take_while(|i| tops[*i] == tops[c]).last().unwrap_or(c);
                        let hi = (c..wide).take_while(|i| tops[*i] == tops[c]).last().unwrap_or(c);
                        let (lo, hi) = ((x0 + lo as i32) as f32 + 0.7, (x0 + hi as i32) as f32 + 0.3);
                        let (lo, hi) = (lo.max(x - 3.0), hi.min(x + 3.0));
                        self.foe(k - b'0', x, h as f32, -1.0, lo.min(x), hi.max(x), land);
                    }
                    _ => {}
                }
            }
        }
        //  (what is forgotten behind her is forgotten in the order it stands in)
        self.plats.sort_by(|a, b| a.x.total_cmp(&b.x));
        self.fish.sort_by(|a, b| a.x.total_cmp(&b.x));
        self.haz.sort_by(|a, b| a.x.total_cmp(&b.x));
        self.foes.sort_by(|a, b| a.hi.total_cmp(&b.hi));
        // she comes off it onto level ground
        self.add_ground(4, 2);
    }

    fn extend(&mut self) {
        // (nothing is made past the dragon's arena while the dragon is in it)
        while (self.gen_x as f32) < self.cam + VW + 6.0 && self.fighting().is_none() {
            self.piece();
        }
    }

    /// What she has left behind is forgotten.
    fn forget(&mut self) {
        let edge = self.cam - 3.0;
        while self.ground.first().is_some_and(|g| ((g.x + g.w) as f32) < edge) {
            let g = self.ground.remove(0);
            for c in g.x..g.x + g.w {
                self.cols.remove(&c);
            }
        }
        while self.plats.first().is_some_and(|l| (l.x + l.w).max(l.b) < edge) {
            self.plats.remove(0);
        }
        while self.fish.first().is_some_and(|f| f.x < edge) {
            self.fish.remove(0);
        }
        while self.foes.first().is_some_and(|e| e.hi < edge) {
            self.foes.remove(0);
        }
        while self.items.first().is_some_and(|i| i.x < edge) {
            self.items.remove(0);
        }
        while self.haz.first().is_some_and(|z| z.x + z.w < edge) {
            self.haz.remove(0);
        }
    }

    /// A world from nothing: the start of a run, or (easy mode, `from` tiles further on) the start of the land she ran out of hearts in, with what
    /// she has eaten and how far she got kept.
    fn new_world(&mut self, from: Option<f32>) {
        let at = from.unwrap_or(0.0);
        (self.wind, self.gust, self.gust_in) = (0.0, 0.0, 3.5);
        self.cols.clear();
        self.ground.clear();
        self.plats.clear();
        self.fish.clear();
        self.foes.clear();
        self.items.clear();
        self.haz.clear();
        self.drops.clear();
        self.splashes.clear();
        self.shots.clear();
        self.pools.clear();
        self.fly = None;
        self.regen = 0.0;
        if from.is_none() {
            self.clock = 0.0;
            self.bio = 0;
            self.skip = 0;
            self.lap = 1;
            self.org = START;
            self.arena = None;
            self.dragon = None;
            self.bonus = 0;
            self.newbest_time = false;
        }
        self.next_item = at + START + self.rng.i(30, 50) as f32;
        self.gen_x = at as i32 - 4;
        self.gen_h = 2;
        self.last_pit = true;
        self.cam = at;
        // (easy mode, out of hearts in the dragon's arena: a few steps before it, and the dragon whole again)
        match self.fighting().map(|a| a.x) {
            Some(ax) if from.is_some() => {
                self.gen_x = ax - 10;
                self.add_ground(10, 2);
                self.build_arena();
            }
            _ => {
                self.add_ground(START as i32 + 12 + 4, 2);
            }
        }
        self.p = Peek { x: at + START, y: 2.0, dir: 1.0, on: true, chomp: 9.0, swing: 9.0, safe_x: at + START, safe_y: 2.0, prev_y: 2.0, burst: 9.0, ..Peek::default() };
        if from.is_some() {
            self.hearts = self.max_hearts;
        } else {
            self.hearts = 3;
            self.max_hearts = 3;
            self.fish_n = 0;
            self.stomps = 0;
            self.far = START;
            self.nite = if self.who == 1 { 1.0 } else { 0.0 };
        }
        self.streak = 0;
        self.streak_t = 0.0;
        self.combo = 0;
        self.extend();
        self.newbest = false;
    }

    /// Easy mode, out of hearts: she is back where the land she is in began (the wasteland, two lengths long: where its first began), with
    /// all her hearts, and the run goes on.
    fn again(&mut self) {
        self.keep_best();
        // (in the dragon's arena: back a few steps before it, and the fight again from the start)
        if let Some(ax) = self.fighting().map(|a| a.x).filter(|ax| self.p.x >= *ax as f32 - 2.0) {
            self.new_world(Some(ax as f32 - 6.0));
            self.p.inv = 2.0;
            self.bio = 5;
            self.shout("TRY AGAIN");
            self.snd(Snd::Shrink);
            return;
        }
        // (an arena made ahead of her, not yet reached, is made again when she gets there)
        if self.fighting().is_some() {
            self.arena = None;
            self.dragon = None;
        }
        let mut n = fl((self.p.x - self.org).max(0.0) / self.zone);
        if n > 0 && self.biome(self.org + (n as f32 - 0.5) * self.zone) == self.biome(self.p.x) {
            n -= 1;
        }
        self.new_world(Some(self.org - START + n as f32 * self.zone));
        self.p.inv = 2.0;
        self.bio = self.biome(self.p.x);
        self.shout("TRY AGAIN");
        self.snd(Snd::Shrink);
    }

    /// The score so far, kept if it is the best yet: at a game over, when a run is left before its end (started over, paused, or the game
    /// closed), and in easy mode each time her hearts run out.
    pub fn keep_best(&mut self) {
        let s = self.score();
        if s > self.best && !self.demo && !self.cheat {
            self.best = s;
            self.kept = true;
            self.emit(Ev::Save);
        }
    }

    /// Whether the score is the best there has been (it may be kept already, from earlier in this very run).
    fn is_best(&self) -> bool {
        let s = self.score();
        s > 0 && !self.cheat && (s > self.best || (self.kept && s == self.best))
    }

    fn game_over(&mut self) {
        self.state = OVER;
        let s = self.score();
        self.newbest = self.is_best();
        self.final_text = format!("{} points · {} {} · {} m", commas(s), self.fish_n, if self.who == 1 { "flames" } else { "fish" }, self.dist());
        self.keep_best();
        self.snd(Snd::Over);
    }

    /// The dragon beaten: the first time, the card that says so (and then round again, from the meadow); the second, the run is won.
    fn beaten(&mut self) {
        if let Some(a) = self.arena.as_mut() {
            a.done = true;
            a.club = None;
        }
        self.p.club = false;
        self.shots.clear();
        self.pools.clear();
        self.emit(Ev::Victory);
        self.snd(Snd::Fanfare);
        // the first time it is ever beaten, Akane is there to choose on the title from then on
        self.new_who = !self.unlocked && !self.demo;
        if self.new_who {
            self.unlocked = true;
            self.emit(Ev::Save);
        }
        if self.lap == 1 {
            self.state = VICTORY;
            // the lands are counted from the far end of the arena now
            self.org = self.arena.as_ref().map_or(self.p.x, |a| a.x2 as f32);
            self.land0 = 0;
            self.skip = 0;
            return;
        }
        self.state = WON;
        let s = self.score();
        self.newbest = self.is_best();
        self.newbest_time = (self.best_time <= 0.0 || self.clock < self.best_time) && !self.cheat;
        self.final_text = format!("{} points · {} {} · {} m", commas(s), self.fish_n, if self.who == 1 { "flames" } else { "fish" }, self.dist());
        if !self.demo && !self.cheat {
            if self.newbest {
                self.best = s;
            }
            if self.newbest_time {
                self.best_time = self.clock;
            }
            self.emit(Ev::Save);
        }
    }

    /// A heart lost. With none left the run is over; else she is safe for a moment.
    fn lose_heart(&mut self) -> bool {
        self.combo = 0;
        self.hearts -= 1;
        self.regen = 0.0;
        self.emit(Ev::Hurt);
        self.snd(Snd::Hurt);
        self.p.inv = 1.6;
        self.p.hurt = 0.45;
        if self.hearts <= 0 {
            if self.easy && !self.demo {
                self.again()
            } else {
                self.game_over()
            }
            return false;
        }
        true
    }

    /// Something hurt her, from `from_x`: big, she is small again and that is all; else a heart. She is thrown back from it. Not while she blinks,
    /// and not with a star. False when that was the last heart.
    fn hit(&mut self, from_x: f32) -> bool {
        if self.p.inv > 0.0 || self.p.star > 0.0 {
            return true;
        }
        self.combo = 0;
        if self.p.big > 0.0 || self.p.shark > 0.0 {
            // big, or a shark: she is herself again, and that is all (big goes first)
            if self.p.big > 0.0 {
                self.p.big = 0.0
            } else {
                self.p.shark = 0.0
            }
            self.p.inv = 1.2;
            self.p.hurt = 0.45;
            self.emit(Ev::Hurt);
            self.snd(Snd::Shrink);
        } else if !self.lose_heart() {
            return false;
        }
        self.p.vy = 9.0;
        self.p.on = false;
        self.p.vx = if self.p.x < from_x { -5.5 } else { 5.5 };
        true
    }

    /// As a shark, a bite: for a moment whatever critter is just in front of her goes (see `foes`), and she lunges at it.
    pub fn bite(&mut self) {
        let p = &mut self.p;
        if self.state != PLAY || p.shark <= 0.0 || p.bite_cd > 0.0 {
            return;
        }
        p.bite = 0.32;
        p.bite_cd = 0.55;
        p.chomp = 0.0;
        p.vx = (p.vx + p.dir * 4.0).clamp(-11.0, 11.0);
        self.emit(Ev::Chomp);
        self.snd(Snd::Bite);
    }

    /// Akane's blood moon, 0 to 1: how far through this time round the lands the tile `x` is (nothing at its start, full at the dragon; it
    /// starts again pale the second time round). It is always night for her, and as the moon comes on it reddens and there are more
    /// critters, quicker ones. Peek has none.
    pub fn moon_at(&self, x: f32) -> f32 {
        if self.who != 1 {
            return 0.0;
        }
        // (counted as the lands are: one skipped, or a run that starts further on, is that much nearer the dragon)
        (((x - self.org).max(0.0) / self.zone + (self.land0 + self.skip) as f32) / 7.0).clamp(0.0, 1.0)
    }
    pub fn moon(&self) -> f32 {
        self.moon_at(self.p.x)
    }

    /// Akane's sword after a swing at nothing, 1 to 0: how much of the wait before she can swing again is left.
    pub fn spent(&self) -> f32 {
        if self.who == 1 && !self.p.swing_live && !self.p.swing_met && self.p.swing_cd > 0.0 {
            (self.p.swing_cd / SWING_MISS).min(1.0)
        } else {
            0.0
        }
    }

    /// Whether there is something in her hands to swing: the dragon's bone, once Peek has picked it up; Akane's sword, always.
    pub fn armed(&self) -> bool {
        self.p.club || self.who == 1
    }
    /// Akane has the red katana (picked up where Peek would find a shark): her slash reaches far.
    pub fn long_blade(&self) -> bool {
        self.who == 1 && self.p.shark > 0.0
    }

    /// X, a click, the controller's X: a swing of the bone if she has it (Akane: a slash of her sword, always), else a bite if she is a shark.
    pub fn act(&mut self) {
        if self.armed() {
            self.swing()
        } else {
            self.bite()
        }
    }

    /// A swing of the dragon's bone: what it meets in front of her goes back where it came from (see `shots_step`). Akane's sword is swung
    /// the same way, and a critter it meets is gone as well (see `foes_step`).
    pub fn swing(&mut self) {
        let armed = self.armed();
        let p = &mut self.p;
        if self.state != PLAY || !armed || p.swing_cd > 0.0 || p.grab > 0.0 {
            return;
        }
        p.swing = 0.0;
        p.swing_cd = 0.3;
        p.swing_live = self.who == 1;
        p.swing_met = false;
        p.swing_rang = false;
        self.emit(Ev::Swing);
        self.snd(Snd::Swing);
    }

    pub fn new_game(&mut self) {
        // (the run left behind, if there was one)
        self.keep_best();
        self.kept = false;
        // (the password's runs start just before the dragon; any other starts in the meadow)
        if !self.demo {
            self.land0 = if self.warp { 7 } else { 0 };
            self.cheat = self.warp;
        }
        self.new_world(None);
        self.state = PLAY;
        self.bio = self.biome(self.p.x);
        self.snd(Snd::Start);
        self.emit(Ev::Music);
    }

    pub fn pause(&mut self) {
        if self.state == PLAY {
            self.state = PAUSED;
            // (a page can be closed without a word: a run is paused first, when it goes out of sight)
            self.keep_best();
        }
    }
    /// Enter, or the button: play (again), or go on.
    pub fn go(&mut self) {
        if self.state == PAUSED {
            self.state = PLAY;
        } else if self.state == VICTORY {
            // round again: the meadow is ahead, past the dragon's bones
            self.state = PLAY;
            self.lap = 2;
            self.shout("ROUND 2");
            self.snd(Snd::Start);
        } else if self.state == TITLE || self.state == OVER || self.state == WON {
            self.new_game();
        }
    }
    /// The switch on the title: easy mode, on or off.
    pub fn toggle_easy(&mut self) {
        if self.state != TITLE {
            return;
        }
        self.easy = !self.easy;
        self.emit(Ev::Save);
    }

    /// Who runs, chosen on the title (once there is a choice).
    pub fn pick(&mut self, who: u8) {
        if self.state != TITLE || !self.unlocked || who > 1 || who == self.who {
            return;
        }
        self.who = who;
        self.snd(Snd::Start);
        self.emit(Ev::Save);
        // (the title's song is the meadow's, and Akane's meadow has its own; and her sky is the night's)
        self.emit(Ev::Music);
        self.nite = if who == 1 { 1.0 } else { 0.0 };
    }

    /// A key went down: its name as X names it (`space`, `Return`, `Left`…), a letter in lower case.
    pub fn key_down(&mut self, k: &str) {
        match k {
            "q" => return self.emit(Ev::Bye),
            "m" => {
                self.muted = !self.muted;
                return self.emit(Ev::Mute);
            }
            "Return" | "KP_Enter" => return self.go(),
            "r" => return self.new_game(),
            "p" | "Escape" => {
                if self.state == PLAY {
                    self.pause()
                } else if self.state == PAUSED {
                    self.go()
                }
                return;
            }
            _ => {}
        }
        // the password, typed on the title, the card at the end of a run or while she plays: a run that starts just before the dragon (and so do runs started over
        // from it, until the game is closed). Its letters are none of q, m, r or p, which do something of their own above
        self.typed.push_str(k);
        let n = self.typed.chars().count();
        if n > 16 {
            self.typed = self.typed.chars().skip(n - 16).collect();
        }
        if self.typed.ends_with(PASSWORD) && (matches!(self.state, TITLE | OVER | WON) || (self.state == PLAY && self.fighting().is_none())) && !self.demo {
            self.typed.clear();
            self.warp = true;
            self.new_game();
            self.shout("TO THE DRAGON!");
            return;
        }
        if self.state != PLAY {
            // (not on the cards that come up while she plays: a jump held as it comes would wave it away unread)
            if k == "space" && (self.state == TITLE || self.state == PAUSED) {
                self.go();
            }
            // (on the title, left and right choose who runs)
            match k {
                "Left" | "a" => self.pick(0),
                "Right" | "d" => self.pick(1),
                _ => {}
            }
            return;
        }
        // typed while playing, n y a: on to the next land. The ground already made stays as it is; what comes after is the new land's.
        // (what she did up to here counts; a run that skips lands sets no bests after it)
        if self.typed.ends_with("nya") && self.fighting().is_none() {
            self.typed.clear();
            self.keep_best();
            self.cheat = true;
            let was = self.biome(self.p.x);
            if was == 5 {
                // (from the Barrens: on to the dragon, whose arena is the next thing made)
                while self.lapn(self.gen_x as f32) < 7 {
                    self.skip += 1;
                }
            } else {
                loop {
                    self.skip += 1;
                    if self.biome(self.p.x) != was {
                        break;
                    }
                }
            }
        }
        if matches!(k, "space" | "Up" | "w" | "z") {
            self.p.buf = 0.12;
        }
        if matches!(k, "Down" | "s") {
            self.p.low = 0.12;
        }
        if matches!(k, "x" | "f" | "j") {
            self.act();
        }
    }

    // ── every frame ──
    /// The hands: which way, whether jump is held, from the keys and a game controller. In the demo the game's own: always right, and a jump when
    /// there is a pit or a critter just ahead.
    fn hands(&mut self, h: &Hands) -> (f32, bool) {
        if self.still || self.p.grab > 0.0 {
            return (0.0, false);
        }
        self.lift = (h.jump || h.high) as i32 as f32 - h.down as i32 as f32;
        if self.demo && self.airborne() {
            return self.demo_flies();
        }
        // the demo, at the dragon: fetch the bone, stand a little way off, hit back what comes near and jump its spikes
        if self.demo && self.dragon.as_ref().is_some_and(|d| d.phase >= 1 && d.phase <= 3) {
            let (px, py) = (self.p.x, self.p.y);
            let ax = self.arena.as_ref().map_or(px, |a| a.x as f32);
            let want = self.arena.as_ref().and_then(|a| a.club).unwrap_or(ax + 4.2);
            let mut dir = if px < want - 0.3 { 1.0 } else if px > want + 0.3 { -1.0 } else { 0.0 };
            let mut swing = false;
            for s in &self.shots {
                let dx = s.x - px;
                if (s.k == 1 || s.k == 2) && dx > -0.2 && dx < 1.5 && s.y < py + 2.6 {
                    swing = true;
                }
                if s.k == 3 && dx > -0.4 && dx < 1.7 && self.p.on {
                    self.p.buf = 0.1;
                }
            }
            if swing && self.armed() {
                self.p.dir = 1.0;
                dir = 0.0;
                self.swing();
            }
            // (and off lava, and away from where a fireball will come down: to the nearest clear ground)
            let hot: Vec<(f32, f32)> = self.pools.iter().map(|p| (p.x, p.w / 2.0 + HW + 0.1)).chain(self.shots.iter().filter(|s| s.k == 5).map(|s| (land_x(s), POOL_W / 2.0 + HW + 0.15))).collect();
            if !hot.is_empty() {
                let wall = self.dragon.as_ref().map_or(px + 9.0, |d| d.x - WALL);
                let clear = |x: f32| hot.iter().all(|(c, r)| (x - c).abs() > *r);
                let from = if clear(want) { want } else { px };
                let safe = (0..80).map(|i| ax + 0.4 + i as f32 * 0.1).filter(|x| *x < wall - 0.4 && clear(*x)).min_by(|a, b| (a - from).abs().total_cmp(&(b - from).abs()));
                if let Some(x) = safe.filter(|_| !clear(px) || !clear(want)) {
                    dir = if px < x - 0.15 { 1.0 } else if px > x + 0.15 { -1.0 } else { 0.0 };
                }
            }
            // (not against its chin while it slams, where the spikes come up; and still while they come at her, so her jump is timed
            // right; unless she is standing in lava)
            let on_lava = self.pools.iter().any(|p| (p.x - px).abs() < p.w / 2.0 + HW);
            if let Some(d) = self.dragon.as_ref().filter(|d| d.act == 2) {
                if px > d.x - WALL - 1.3 {
                    dir = -1.0;
                }
            }
            if !on_lava && self.shots.iter().any(|s| s.k == 3 && s.x - px > -0.4 && s.x - px < 2.6) {
                dir = 0.0;
            }
            //  (back to the far end as it draws its breath, and in again to hit it when it is spent)
            if let Some(d) = self.dragon.as_ref().filter(|d| d.phase == 2) {
                let (wall, act) = (d.x - WALL, d.act);
                if act == 5 {
                    dir = if px > ax + FIRE_SHORT * 0.6 { -1.0 } else { 0.0 };
                } else if act == 6 {
                    dir = if px < wall - 1.2 { 1.0 } else { 0.0 };
                    if dir == 0.0 {
                        self.p.dir = 1.0;
                        self.swing();
                    }
                }
            }
            return (dir, true);
        }
        if self.demo {
            let (px, py) = (self.p.x, self.p.y);
            let mut ahead = false;
            for d in 0..3 {
                let tp = self.top(fl(px + 0.4 + d as f32 * 0.5));
                if tp != py && tp < py - 0.5 {
                    ahead = true;
                }
            }
            if self.top(fl(px + 0.8)) > py {
                ahead = true;
            }
            for e in &self.foes {
                // (a bat that is high enough is run under)
                if e.dead.is_none() && e.x > px && e.x - px < 1.9 && (e.y - py).abs() < if e.k == 4 { 1.45 } else { 2.0 } {
                    ahead = true;
                }
            }
            // (it waits for what is falling ahead of it, and for what is leaping out of the pit in front of it)
            let wait = self.haz.iter().any(|z| z.k == 5 && z.t >= 0.0 && z.broke == 0.0 && z.x - px > 0.5 && z.x - px < 2.6)
                || (self.p.on && self.haz.iter().any(|z| z.k == 6 && z.x - px > 0.0 && z.x - px < 4.2 && Game::squirt_free(self.clock, z.id)));
            if wait {
                return (0.0, false);
            }
            for z in &self.haz {
                if z.k == 1 && z.x - px < 0.7 && z.x + z.w > px {
                    ahead = true;
                }
                if (z.k == 2 || z.k == 4) && z.x - px < 1.4 && z.x > px {
                    ahead = true;
                }
            }
            if self.who == 1 {
                // (Akane: a slash at a critter as it comes within her sword's reach)
                let near = if self.p.shark > 0.0 { 3.4 } else { 1.8 };
                // (but not at a warded one, which she jumps as Peek does, unless she has the katana that cuts through)
                let long = self.p.shark > 0.0;
                if self.foes.iter().any(|e| e.dead.is_none() && (long || !e.ward) && e.x > px && e.x - px < near && (e.y - py).abs() < 1.5)
                    && !self.foes.iter().any(|e| e.dead.is_none() && e.ward && !long && e.x > px && e.x - px < 1.9 && (e.y - py).abs() < 2.0)
                {
                    self.swing();
                    ahead = false;
                }
            } else if self.p.shark > 0.0 && self.foes.iter().any(|e| e.dead.is_none() && e.x > px && e.x - px < 1.7 && (e.y - py).abs() < 1.5) {
                self.bite();
                ahead = false;
            }
            //  (with winged boots, once more at the top of a jump)
            let again = !self.p.on && self.p.air && self.p.wings > 0.0 && self.p.vy < 1.0;
            if (ahead && self.p.on) || again {
                self.p.buf = 0.1;
            }
            return (1.0, true);
        }
        let mut dir = (h.right as i32 - h.left as i32) as f32;
        let mut jump = h.jump;
        if let Some(g) = h.pad {
            if g.lx.abs() > 0.3 {
                dir = if g.lx > 0.0 { 1.0 } else { -1.0 };
            }
            if g.right {
                dir = 1.0
            } else if g.left {
                dir = -1.0
            }
            if g.a && !self.pad_a {
                self.p.buf = 0.12;
            }
            self.pad_a = g.a;
            if g.x && !self.pad_x {
                self.act();
            }
            self.pad_x = g.x;
            if g.down && !self.pad_down {
                self.p.low = 0.12;
            }
            self.pad_down = g.down;
            if g.up || g.a || g.ly > 0.3 {
                self.lift = 1.0;
            } else if g.down || g.ly < -0.3 {
                self.lift = -1.0;
            }
            jump = jump || self.pad_a;
        }
        (dir, jump)
    }

    /// A fall into a pit: a heart, and her size and speed if catnip (or the mask) had made her big, and she comes back in a bubble, floating over ground she can stand on: the last she stood on, or if
    /// the view has left that behind (or what is there now would hurt her), the first there is to the right of it. The bubble floats
    /// a moment (it can be steered a little, and a jump bursts it), then bursts and lets her down; nothing hurts her meanwhile.
    fn fell(&mut self) {
        // (thrown into the pit by what leapt out of it: that cost a heart already)
        if !std::mem::take(&mut self.p.spared) && !self.lose_heart() {
            return;
        }
        // (and what catnip, or the oni's mask, gave her is gone: she is her own size and speed again)
        if self.p.big > 0.0 {
            self.p.big = 0.0;
            self.snd(Snd::Shrink);
        }
        let from = self.p.safe_x.max(self.cam + 1.5);
        let wall = self.dragon.as_ref().filter(|d| d.phase < 4 && self.fighting().is_some()).map_or(f32::MAX, |d| d.x - WALL - 1.0);
        let good = |c: i32| {
            let x = c as f32 + 0.5;
            self.top(c) > 0.0 && self.top(c) < 50.0 && x < wall && !self.haz.iter().any(|z| matches!(z.k, 1 | 2 | 4) && x > z.x - 0.8 && x < z.x + z.w.max(0.0) + 0.8)
        };
        let c0 = fl(from);
        let c = (c0..c0 + VW as i32).find(|c| good(*c)).or_else(|| (c0..c0 + VW as i32).find(|c| self.top(*c) > 0.0 && self.top(*c) < 50.0));
        let (x, ground) = match c {
            Some(c) => (c as f32 + 0.5, self.top(c)),
            None => (from, self.p.safe_y),
        };
        let p = &mut self.p;
        p.x = x.min(wall);
        p.float_y = ground + BUBBLE_UP;
        p.y = p.float_y;
        p.prev_y = p.y;
        p.safe_x = p.x;
        p.safe_y = ground;
        p.vx = 0.0;
        p.vy = 0.0;
        p.on = false;
        p.ride = None;
        p.rising = false;
        p.coy = 0.0;
        p.buf = 0.0;
        p.bubble = BUBBLE_S;
        p.inv = p.inv.max(BUBBLE_S + 1.0);
    }

    /// In her bubble: it bobs where it is, drifts as she steers it (not into a wall, nor out of the view), and bursts when its time is up
    /// or she jumps. True while she is in it.
    fn float(&mut self, dt: f32, dir: f32) -> bool {
        self.p.burst += dt;
        if self.p.bubble <= 0.0 {
            return false;
        }
        let (cam, clock) = (self.cam, self.clock);
        let was = self.p.bubble;
        let nx = (self.p.x + self.p.vx * dt).max(cam + 0.6);
        let free = self.top(fl(nx + 0.3 * self.p.vx.signum())) < self.p.float_y - 0.3;
        let p = &mut self.p;
        p.bubble -= dt;
        p.vx = approach(p.vx, dir * BUBBLE_V, 14.0 * dt);
        if dir != 0.0 {
            p.dir = dir;
        }
        if free {
            p.x = nx;
        } else {
            p.vx = 0.0;
        }
        p.y = p.float_y + 0.13 * (clock * 4.5).sin();
        p.prev_y = p.y;
        p.vy = 0.0;
        p.on = false;
        p.inv = p.inv.max(1.0);
        if p.bubble <= 0.0 || (p.buf > 0.0 && was < BUBBLE_S - 0.35) {
            p.bubble = 0.0;
            p.buf = 0.0;
            p.burst = 0.0;
            p.vx *= 0.5;
            self.snd(Snd::Pop);
        }
        true
    }

    /// The ledges that slide go on, and carry her if she stands on one.
    fn slide(&mut self, dt: f32) {
        let clock = self.clock;
        // (and the ones that crumble: stood on, one holds a moment, falls, and is there again a while after)
        let mut gave = false;
        for l in self.plats.iter_mut().filter(|l| l.k == 2) {
            if l.t > 0.0 {
                let was = l.t;
                l.t += dt;
                gave |= was < CRUMBLE_S && l.t >= CRUMBLE_S;
                if l.t > CRUMBLE_BACK {
                    l.t = 0.0;
                }
            } else if self.p.ride == Some(l.id) && self.p.on {
                l.t = 0.0001;
            }
        }
        if gave {
            self.snd(Snd::Crack);
        }
        for l in self.plats.iter_mut().filter(|l| l.k == 1) {
            let nx = l.a + (l.b - l.a - l.w) * (0.5 - 0.5 * (clock * l.spd + l.ph).cos());
            if self.p.ride == Some(l.id) && self.p.on {
                self.p.x += nx - l.x;
            }
            l.x = nx;
        }
    }

    /// How high a sprinkler spouts now, 0 to 1.
    pub fn spout(clock: f32, id: u32) -> f32 {
        let ph = (clock + id as f32 * 0.37).rem_euclid(3.0);
        (ph / 0.15).clamp(0.0, 1.0) * ((1.3 - ph) / 0.15).clamp(0.0, 1.0)
    }

    /// How high what leaps out of a pit is now (its foot), the pit's rim at `rim`; nothing while it is under.
    pub fn leap(clock: f32, id: u32, rim: f32) -> Option<f32> {
        let u = (clock + id as f32 * 0.37).rem_euclid(LEAP_S) / LEAP_UP;
        (u < 1.0).then(|| -1.2 + (rim + LEAP_H + 1.2) * 4.0 * u * (1.0 - u))
    }
    /// (The demo's: whether what leaps is out, or about to be: no time to jump its pit.)
    fn squirt_free(clock: f32, id: u32) -> bool {
        let ph = (clock + id as f32 * 0.37).rem_euclid(LEAP_S);
        ph < LEAP_UP * 0.8 || ph > LEAP_S - 0.5
    }
    /// And whether it is on its way down.
    pub fn leap_falls(clock: f32, id: u32) -> bool {
        (clock + id as f32 * 0.37).rem_euclid(LEAP_S) / LEAP_UP > 0.5
    }
    /// How far through its wait a llama is, in seconds: it spits as this comes round to 0 (and draws its head back just before).
    pub fn squirt(clock: f32, id: u32) -> f32 {
        (clock + id as f32 * 0.61).rem_euclid(SQUIRT_S)
    }

    /// What falls from above: it lets go when she is near, its mark is on the ground a moment, it comes down, and breaks there (or on her).
    fn falls_step(&mut self, dt: f32) {
        let (hw, ph) = self.size();
        let cam = self.cam;
        let mut broke = None;
        for i in 0..self.haz.len() {
            let p = &self.p;
            let (px, py) = (p.x, p.y);
            let z = &mut self.haz[i];
            if z.k != 5 {
                continue;
            }
            if z.broke > 0.0 {
                z.broke += dt;
                continue;
            }
            if z.t < 0.0 {
                if z.x - px < FALL_NEAR && z.x < cam + VW + 1.0 {
                    z.t = 0.0;
                }
                continue;
            }
            z.t += dt;
            if z.t < FALL_WARN {
                continue;
            }
            z.fy -= FALL_V * dt;
            let (zx, on_her) = (z.x, (px - z.x).abs() < hw + 0.32 && z.fy < py + ph && z.fy + 1.0 > py);
            if on_her || z.fy <= z.y {
                z.fy = z.fy.max(z.y);
                z.broke = 0.0001;
                broke = Some((zx, z.fy));
                if on_her && !self.hit(zx) {
                    return;
                }
            }
        }
        if let Some((x, y)) = broke {
            self.hx = x;
            self.hy = y + 0.3;
            self.snd(Snd::Thud);
        }
        self.haz.retain(|z| z.k != 5 || z.broke < 0.7);
    }

    /// The llamas spit at her, and their drops fall: one that lands on her costs what a critter does.
    fn drops_step(&mut self, dt: f32) {
        let (hw, ph) = self.size();
        let (px, py, cam, clock) = (self.p.x, self.p.y, self.cam, self.clock);
        let mut squirted = false;
        for e in self.foes.iter().filter(|e| e.k == 5 && e.dead.is_none()) {
            let dx = px - e.x;
            if Game::squirt(clock, e.id) < dt && dx.abs() < SQUIRT_FAR && dx.abs() > 0.9 && e.x < cam + VW && e.x > cam {
                // (aimed at where she is, from its lips: it is in the air four fifths of a second, so one who keeps moving is missed)
                let (sx, sy) = (e.x + dx.signum() * 0.75, e.y + 1.82);
                let vy = ((py + 0.6 - sy) / 0.8 + DROP_G * 0.4).clamp(3.0, 9.0);
                self.drops.push(Drop { x: sx, y: sy, vx: ((px - sx) / 0.8).clamp(-10.0, 10.0), vy });
                squirted = true;
            }
        }
        if squirted {
            self.snd(Snd::Squirt);
        }
        let mut i = self.drops.len();
        while i > 0 {
            i -= 1;
            let d = &mut self.drops[i];
            d.vy -= DROP_G * dt;
            d.x += d.vx * dt;
            d.y += d.vy * dt;
            let (dx, dy) = (d.x, d.y);
            if (dx - px).abs() < hw + 0.12 && dy > py - 0.1 && dy < py + ph {
                self.drops.remove(i);
                self.splashes.push(Splash { x: dx, y: dy, age: 0.0 });
                if !self.hit(dx) {
                    return;
                }
            } else if dy <= self.top(fl(dx)) || dy < -2.0 {
                self.drops.remove(i);
                self.splashes.push(Splash { x: dx, y: dy.max(self.top(fl(dx))), age: 0.0 });
            }
        }
        for s in self.splashes.iter_mut() {
            s.age += dt;
        }
        self.splashes.retain(|s| s.age < 0.4 && s.y > -1.0);
    }

    /// What is on the ground: lava stepped in and a sprinkler's jet hurt; a cushion throws her up.
    fn ground_things(&mut self) {
        let (hw, ph) = self.size();
        for i in 0..self.haz.len() {
            if self.state != PLAY {
                return;
            }
            let Some(z) = self.haz.get(i).cloned() else { return };
            let p = &self.p;
            let on_it = p.on && (p.y - z.y).abs() < 0.01;
            if z.k == 1 {
                if on_it && p.x > z.x + 0.15 && p.x < z.x + z.w - 0.15 {
                    let from = p.x + p.dir;
                    if !self.hit(from) {
                        return;
                    }
                }
            } else if z.k == 2 {
                let lv = Game::spout(self.clock, z.id);
                if lv > 0.3 && (p.x - z.x).abs() < hw + 0.2 && p.y < z.y + 3.0 * lv && p.y + 1.0 > z.y && !self.hit(z.x) {
                    return;
                }
            } else if z.k == 4 {
                if (p.x - z.x).abs() < hw + 0.2 && p.y < z.y + 1.25 && p.y + ph > z.y && !self.hit(z.x) {
                    return;
                }
            } else if z.k == 6 {
                if let Some(y) = Game::leap(self.clock, z.id, z.y) {
                    if (p.x - z.x).abs() < hw + 0.3 && p.y < y + 0.7 && p.y + ph > y && p.inv <= 0.0 && p.star <= 0.0 {
                        if !self.hit(z.x) {
                            return;
                        }
                        self.p.spared = true;
                    }
                }
            } else if z.k == 5 {
            } else if on_it && (p.x - z.x).abs() < 0.55 + hw * 0.5 {
                let p = &mut self.p;
                p.vy = 21.0;
                p.air = true;
                p.on = false;
                p.rising = false;
                p.coy = 0.0;
                self.bid = z.id;
                self.emit(Ev::Boing);
                self.snd(Snd::Boing);
            }
        }
    }

    fn step(&mut self, dt: f32, dir: f32, jump: bool) {
        if self.airborne() {
            return self.glide(dt, dir);
        }
        if self.float(dt, dir) {
            return;
        }
        let (hw, _) = self.size();
        let maxv = if self.p.star > 0.0 || self.p.big > 0.0 { MAXV * 1.2 } else { MAXV };
        // running
        // on ice (the ground's, not a ledge's) she is slow to start and slower to stop
        let icy = self.p.on && self.p.ride.is_none() && self.biome(self.p.x) == 1;
        let cam = self.cam;
        let wind = self.wind;
        let p = &mut self.p;
        // into the wind she is slower (less so in the air: a jump still carries), with it a little faster, and standing she is pushed back
        let into = if p.on { 0.45 } else { 0.2 } * wind;
        if dir != 0.0 {
            let want = if dir > 0.0 { maxv * (1.0 - into) } else { -maxv * (1.0 + 0.2 * wind) };
            p.vx = approach(p.vx, want, if icy { 15.0 } else if p.on { 55.0 } else { 34.0 } * dt);
            p.dir = dir;
        } else {
            p.vx = approach(p.vx, -2.2 * wind, if icy { 5.0 } else if p.on { 48.0 } else { 10.0 } * dt);
        }
        // jumping: asked a little early or a little late still counts, and letting go cuts it short
        p.buf = (p.buf - dt).max(0.0);
        p.coy = if p.on { 0.09 } else { (p.coy - dt).max(0.0) };
        if p.on {
            p.air = true;
            p.spin = 0.0;
        }
        p.spin = (p.spin - dt).max(0.0);
        // down, on a ledge: she lets herself drop through it (one ledge for each press; the ground holds her)
        p.low = (p.low - dt).max(0.0);
        if let Some(id) = p.ride.filter(|_| p.on && p.low > 0.0) {
            p.through = Some(id);
            p.on = false;
            p.ride = None;
            p.low = 0.0;
            p.coy = 0.0;
            p.vy = -3.0;
        }
        let (mut jumped, mut flew) = (false, false);
        if p.buf > 0.0 && p.coy > 0.0 {
            p.vy = JUMP;
            p.on = false;
            p.coy = 0.0;
            p.buf = 0.0;
            p.rising = true;
            jumped = true;
        } else if p.buf > 0.0 && !p.on && p.wings > 0.0 && p.air {
            // winged boots: once more, off nothing, head over heels
            p.vy = JUMP2;
            p.buf = 0.0;
            p.air = false;
            p.rising = true;
            p.spin = SPIN_S;
            flew = true;
        }
        if p.rising && !jump && p.vy > 0.0 {
            p.vy *= 0.45;
            p.rising = false;
        }
        if p.vy <= 0.0 {
            p.rising = false;
        }
        p.vy = (p.vy - GRAV * dt).max(-26.0);
        if jumped {
            self.emit(Ev::Jumped);
            self.snd(Snd::Jump);
        }
        if flew {
            self.emit(Ev::Flew);
            self.snd(Snd::Boing);
        }

        // sideways, up to a wall (and the left edge of the view)
        let (px, py, vx) = (self.p.x, self.p.y, self.p.vx);
        let mut nx = px + vx * dt;
        let mut nvx = vx;
        if nx < cam + 0.45 {
            nx = cam + 0.45;
            nvx = nvx.max(0.0);
        }
        // (the dragon is a wall: its great head, resting on the ground)
        if let Some(d) = self.dragon.as_ref().filter(|d| d.phase < 4 && self.fighting().is_some()) {
            if nx > d.x - WALL - hw {
                nx = d.x - WALL - hw;
                nvx = nvx.min(0.0);
            }
        }
        if nvx > 0.0 {
            let c = fl(nx + hw);
            if self.top(c) > py + 0.02 {
                nx = c as f32 - hw - 0.001;
                nvx = 0.0;
            }
        } else if nvx < 0.0 {
            let c = fl(nx - hw);
            if self.top(c) > py + 0.02 {
                nx = c as f32 + 1.0 + hw + 0.001;
                nvx = 0.0;
            }
        }
        self.p.x = nx;
        self.p.vx = nvx;

        // down, onto the ground or a ledge (a ledge only from above)
        self.p.prev_y = py;
        let mut ny = py + self.p.vy * dt;
        let (was_on, fell_at) = (self.p.on, self.p.vy);
        self.p.on = false;
        self.p.ride = None;
        if self.p.vy <= 0.0 {
            let floor_y = self.top(fl(nx - hw)).max(self.top(fl(nx + hw)));
            let mut on_ground = ny <= floor_y;
            if on_ground {
                ny = floor_y;
            }
            for l in self.plats.iter().filter(|l| (l.k != 2 || l.t < CRUMBLE_S) && self.p.through != Some(l.id)) {
                if nx + hw > l.x && nx - hw < l.x + l.w && py >= l.y - 0.001 && ny <= l.y {
                    ny = l.y;
                    on_ground = false;
                    self.p.on = true;
                    self.p.ride = Some(l.id);
                }
            }
            if on_ground {
                self.p.on = true;
                let c = fl(nx);
                if self.top(c) == ny && c as f32 + 0.5 > cam + 0.6 {
                    self.p.safe_x = c as f32 + 0.5;
                    self.p.safe_y = ny;
                }
            }
            if self.p.on {
                self.p.spared = false;
                self.p.vy = 0.0;
                if !was_on && fell_at < -9.0 {
                    self.emit(Ev::Land);
                    self.snd(Snd::Land);
                }
            }
        }
        self.p.y = ny;
        if self.p.on || self.p.through.is_some_and(|id| !self.plats.iter().any(|l| l.id == id && ny > l.y - 0.1)) {
            self.p.through = None;
        }
        if self.p.on {
            self.p.step += self.p.vx.abs() * dt * 1.5;
        }
        if self.p.y < -2.5 {
            self.fell();
        }
    }

    fn foes_step(&mut self, dt: f32, high: bool) {
        let (hw, ph) = self.size();
        // Akane's slash, while it cuts: what is just in front of her (far in front, with the red katana) is gone
        let slash = (self.who == 1 && self.p.swing < SWING_HIT).then(|| if self.p.shark > 0.0 { SLASH_FAR } else { SLASH_NEAR });
        let mut rang = None;
        let mut i = self.foes.len();
        while i > 0 {
            i -= 1;
            if i >= self.foes.len() {
                continue;
            }
            let cam = self.cam;
            let p = self.p.clone();
            let e = &mut self.foes[i];
            let (khw, kh, kv) = KIND[(e.k as usize - 1).min(5)];
            if let Some(d) = e.dead.as_mut() {
                *d += dt;
                if *d > 0.5 {
                    self.foes.remove(i);
                }
                continue;
            }
            if e.x >= cam + VW + 2.0 {
                continue;
            }
            let kv = kv * e.fast;
            if e.k == 3 {
                e.t += dt * e.fast;
                e.y = e.base + (e.t * 2.4).sin().abs() * 2.2;
                e.dir = (e.t * 2.4).cos().abs();
            } else if e.k == 5 {
                // (a llama stands where it is, and turns to her)
                e.dir = if p.x < e.x { -1.0 } else { 1.0 };
            } else {
                if e.k == 4 {
                    // (a bat swoops: down into her way and up out of it, as it goes back and forth)
                    e.t += dt * e.fast;
                    e.y = e.base + BAT_MID + BAT_AMP * (e.t * 1.5).sin();
                }
                e.x += e.dir * kv * dt;
                if e.x < e.lo {
                    e.x = e.lo;
                    e.dir = 1.0;
                } else if e.x > e.hi {
                    e.x = e.hi;
                    e.dir = -1.0;
                }
            }
            let reach = (e.x - p.x) * p.dir;
            if p.bite > 0.0 && reach > -0.4 && reach < hw + khw + 1.9 && e.y < p.y + ph + 0.3 && e.y + kh > p.y - 0.3 {
                e.caught = true;
            }
            let (ex, ey) = (e.x, e.y);
            let cut = slash.is_some_and(|far| reach > -0.4 && reach < hw + khw + far && ey < p.y + ph + 0.5 && ey + kh > p.y - 0.3);
            if cut && e.ward && p.shark <= 0.0 {
                // (warded: the sword rings off it, once a swing, and that swing has met nothing)
                rang = Some((ex, ey + kh * 0.5));
            } else if cut {
                self.p.swing_met = true;
                e.dead = Some(0.0);
                e.gone = true;
                self.stomps += 1;
                // (a streak: each one cut down without her being hurt between is worth ten more than the last, up to a hundred)
                self.combo += 1;
                self.bonus += 10 * (self.combo.min(11) as i32 - 1);
                self.sx = ex;
                self.sy = ey + kh * 0.5;
                // (what shows is the trail of the swing: her own sword's, or the red katana's, which is bigger and shakes the view more)
                if self.long_blade() {
                    self.cut = 2;
                    self.emit(Ev::BigCut);
                    self.snd(Snd::Boom);
                } else {
                    self.cut = 1;
                    self.emit(Ev::Cut);
                    self.snd(Snd::Cut);
                }
                continue;
            }
            if e.caught {
                // bitten: it goes as the jaws shut, wherever she is by then (till then it is in her mouth, and cannot hurt her)
                if p.chomp < 0.26 {
                    continue;
                }
                e.dead = Some(0.0);
                e.gone = true;
                self.stomps += 1;
                self.sx = ex;
                self.sy = ey + kh * 0.5;
                self.cut = 0;
                self.emit(Ev::Boom);
                self.snd(Snd::Boom);
            } else if (p.x - ex).abs() < hw + khw && p.y < ey + kh && p.y + ph > ey {
                if p.star > 0.0 {
                    // with a star, a touch is enough
                    e.dead = Some(0.0);
                    self.stomps += 1;
                    self.sx = ex;
                    self.sy = ey + 0.2;
                    self.emit(Ev::Stomp);
                    self.snd(Snd::Stomp);
                } else if e.k != 6 && p.vy < -0.5 && p.prev_y >= ey + kh * 0.45 {
                    // landed on it: it goes flat, and she bounces (higher with jump held)
                    e.dead = Some(0.0);
                    let high = self.demo || high || self.pad_a;
                    self.p.vy = if high { 14.0 } else { 9.5 };
                    self.p.air = true;
                    self.p.rising = false;
                    self.stomps += 1;
                    self.sx = ex;
                    self.sy = ey + 0.2;
                    self.emit(Ev::Stomp);
                    self.snd(Snd::Stomp);
                } else if !self.hit(ex) {
                    return;
                }
            }
        }
        // (the sword rang off a ward: once a swing)
        if let Some((x, y)) = rang {
            if !self.p.swing_rang {
                self.p.swing_rang = true;
                self.sx = x;
                self.sy = y;
                self.snd(Snd::Crack);
                self.shout("WARDED!  jump on it");
            }
        }
    }

    // ── the Bone Dragon ──
    /// Where a bone she hits goes: its open mouth, on the ground or in the air.
    pub fn maw(&self) -> Option<(f32, f32)> {
        self.fly.as_ref().map(|f| (f.x, f.y)).or_else(|| self.dragon.as_ref().map(Self::mouth))
    }
    /// Where its bones come out (and where a bone hit back goes).
    fn mouth(d: &Dragon) -> (f32, f32) {
        (d.x + MOUTH.0, 2.0 + MOUTH.1)
    }

    /// A bone out of its mouth: `lob` one thrown high to come down on her (it rolls on along the ground if it misses), or else one dropped
    /// at its feet to roll at her.
    fn spit(&mut self, (sx, sy): (f32, f32), wall: f32, lob: bool, ph: i32) {
        let ax = self.arena.as_ref().map_or(self.cam, |a| a.x as f32);
        let quick = if self.lap > 1 { 0.85 } else { 1.0 };
        let (vx, vy) = if lob {
            // to where she is, give or take: slow enough to see coming, and to be hit
            let tx = (self.p.x + (self.rng.f() - 0.5) * 1.8).clamp(ax + 1.0, wall);
            let tt = [1.05, 0.95, 0.85][(ph - 1).clamp(0, 2) as usize] * quick;
            let ty = 2.9;
            ((tx - sx) / tt, (ty - sy + 0.5 * SHOT_G * tt * tt) / tt)
        } else {
            (-4.2 - 0.6 * ph as f32, 1.0)
        };
        // (a rolled one is dropped from the front of its jaw, in front of its claw)
        let (sx, sy) = if lob { (sx, sy) } else { (wall - 0.1, 4.3) };
        let spin = if lob { -520.0 - 300.0 * self.rng.f() } else { -700.0 };
        self.shots.push(Shot { k: 1, x: sx, y: sy, vx, vy, turn: self.rng.f() * 180.0, spin, age: 0.0 });
        self.snd(Snd::Spit);
    }

    fn dragon_step(&mut self, dt: f32) {
        let Some(mut d) = self.dragon.take() else { return };
        let Some(ax) = self.arena.as_ref().map(|a| a.x as f32) else {
            self.dragon = Some(d);
            return;
        };
        d.t += dt;
        d.hurt += dt;
        if self.who == 1 {
            return self.flight_step(d, ax, dt);
        }
        let mut struck = false;
        match d.phase {
            // under the ground until the view has stopped at the arena with her in it: then it gets up
            0 => {
                if self.cam >= ax - 0.05 && self.p.x > ax + 3.0 {
                    d.phase = 1;
                    d.t = 0.0;
                    self.emit(Ev::Rise);
                    self.snd(Snd::Roar);
                    self.shout("THE BONE DRAGON");
                }
            }
            1 => {
                d.mouth = if d.t > 1.6 { ((d.t - 1.6) / 0.3).min(1.0) * ((2.6 - d.t) / 0.3).clamp(0.0, 1.0) } else { 0.0 };
                if d.t >= 1.6 && d.t - dt < 1.6 {
                    self.snd(Snd::Roar);
                }
                if d.t >= 2.6 {
                    d.phase = 2;
                    d.t = 0.0;
                    d.cool = 0.5;
                    d.mouth = 0.0;
                }
            }
            2 => {
                let ph = d.worn();
                let quick = if self.lap > 1 { 0.85 } else { 1.0 };
                if d.act == 0 {
                    d.mouth = (d.mouth - dt * 4.0).max(0.0);
                    d.claw = (d.claw - dt * 4.0).max(0.0);
                    d.cool -= dt;
                    if d.cool <= 0.0 {
                        // (what next: never the same thing twice together, so each comes round often. A slam the likeliest; bones;
                        // fire, its fireballs coming down about the arena, one at her, each leaving a pool of lava a while)
                        //  (hurt, it has more: from a third gone its roar shakes bones down from above, and it breathes fire along the ground,
                        //  more often from two thirds; the far end of the arena is the only place to be then; and that leaves it spent)
                        d.since += 1;
                        let rare = self.rng.f();
                        if self.pools.is_empty() && self.shots.is_empty() && ((ph == 3 && d.since >= 3) || (ph == 2 && d.since >= 4)) && d.last != 5 {
                            d.act = 5;
                            d.act_t = 0.0;
                            d.since = 0;
                            self.snd(Snd::Roar);
                            self.shout("FIRE!  RUN BACK!");
                            self.dragon = Some(d);
                            return;
                        }
                        if ph >= 2 && d.last != 4 && rare < 0.26 {
                            d.act = 4;
                            d.act_t = 0.0;
                            d.fired = 0;
                            d.n = if ph == 2 { 4 } else { 6 };
                            self.snd(Snd::Roar);
                            self.dragon = Some(d);
                            return;
                        }
                        let w = [0.45, 0.3, 0.25];
                        //  (and no fire while there is still lava on the ground from the last, or a fireball in the air: there would be
                        //  nowhere for more to come down, and it would only sit there with its mouth open)
                        let burning = !self.pools.is_empty() || self.shots.iter().any(|s| s.k == 5);
                        let w = [w[0] * (d.last != 2) as u8 as f32, w[1] * (d.last != 1) as u8 as f32, w[2] * (d.last != 3 && !burning) as u8 as f32];
                        let r = self.rng.f() * (w[0] + w[1] + w[2]);
                        if r < w[0] {
                            d.act = 2;
                            // (one wave of spikes or two, two more often the more it is hurt)
                            d.n = 1 + (self.rng.f() < [0.4, 0.55, 0.7][(ph - 1) as usize]) as u8;
                        } else if r >= w[0] + w[1] {
                            d.act = 3;
                            d.n = [2, 3, 3][(ph - 1) as usize];
                            d.fired = 0;
                            self.snd(Snd::Roar);
                        } else {
                            d.act = 1;
                            let w = self.rng.f();
                            d.n = match ph {
                                1 => 2 + (w < 0.4) as u8,
                                2 => 2 + (w < 0.6) as u8,
                                _ => 3 + (w < 0.5) as u8,
                            };
                            d.fired = 0;
                        }
                        d.act_t = 0.0;
                    }
                } else {
                    d.act_t += dt;
                    let t = d.act_t;
                    if d.act == 1 {
                        // its mouth opens, the bones come one after another, and it shuts
                        let last = 0.4 + (d.n as f32 - 1.0) * 0.28;
                        d.mouth = (t / 0.45).min(1.0) * ((last + 0.35 - t) / 0.3).clamp(0.0, 1.0);
                        if d.fired < d.n && t >= 0.4 + d.fired as f32 * 0.28 {
                            // (one thrown high, one rolled, by turns; when it is nearly beaten, mostly thrown)
                            let lob = if ph == 3 { d.fired != 1 } else if d.fired == 0 { self.rng.f() < 0.6 } else { d.fired % 2 == 1 };
                            d.fired += 1;
                            self.spit(Self::mouth(&d), d.x - WALL - 0.6, lob, ph);
                        }
                        if t >= last + 0.4 {
                            d.act = 0;
                            d.last = 1;
                            d.cool = ([0.5, 0.4, 0.3][(ph - 1) as usize] + 0.2 * self.rng.f()) * quick;
                        }
                    } else if d.act == 3 {
                        // fireballs: its mouth opens and its throat glows; then they come one after another, and it shuts
                        let end = FIRE_AT + (d.n as f32 - 1.0) * FIRE_GAP + 0.5;
                        d.mouth = (t / 0.4).min(1.0) * ((end - t) / 0.3).clamp(0.0, 1.0);
                        d.charge = (t / FIRE_AT).min(1.0) * ((end - 0.2 - t) / 0.3).clamp(0.0, 1.0);
                        if d.fired < d.n && t >= FIRE_AT + d.fired as f32 * FIRE_GAP {
                            let first = d.fired == 0;
                            d.fired += 1;
                            self.fireball(Self::mouth(&d), d.x - WALL, first, ph);
                        }
                        if t >= end {
                            d.act = 0;
                            d.last = 3;
                            d.charge = 0.0;
                            d.cool = ([0.6, 0.5, 0.4][(ph - 1) as usize] + 0.2 * self.rng.f()) * quick;
                        }
                    } else if d.act == 4 {
                        // it roars, and bones come down out of the sky: one at her, then about her, each with its mark on the ground
                        d.mouth = (t / 0.3).min(1.0) * ((1.1 - t) / 0.3).clamp(0.0, 1.0);
                        let gap = if ph == 2 { 0.42 } else { 0.34 };
                        if d.fired < d.n && t >= 0.6 + d.fired as f32 * gap {
                            let (lo, hi) = (ax + 0.7, d.x - WALL - 0.4);
                            let x = if d.fired % 2 == 0 { self.p.x.clamp(lo, hi) } else { lo + (hi - lo) * self.rng.f() };
                            d.fired += 1;
                            self.hazard(5, x, 2.0, 0.0);
                            if let Some(z) = self.haz.last_mut() {
                                z.t = 0.0;
                            }
                        }
                        if t >= 0.6 + d.n as f32 * gap + 0.7 {
                            d.act = 0;
                            d.last = 4;
                            d.cool = 0.4 * quick;
                        }
                    } else if d.act == 5 {
                        // it draws its breath, long, the ground lit under it; then fire along the ground, all but the far end of the arena
                        d.charge = (t / (BREATH_IN * 0.8)).min(1.0) * ((BREATH_IN + BREATH_S - t) / 0.2).clamp(0.0, 1.0);
                        d.mouth = (t / 0.6).min(1.0) * ((BREATH_IN + BREATH_S + 0.1 - t) / 0.3).clamp(0.0, 1.0);
                        if t >= BREATH_IN && t - dt < BREATH_IN {
                            self.emit(Ev::Slam);
                            self.snd(Snd::Fire);
                            self.snd(Snd::Boom);
                        }
                        //  (the fire goes out from its mouth: what is far from it burns a moment after what is near)
                        let from = (d.x - WALL + 1.0 - (t - BREATH_IN) * 26.0).max(d.x - DRAGON_AT + FIRE_SHORT);
                        if t > BREATH_IN && t < BREATH_IN + BREATH_S && self.p.x > from && self.p.y < 3.4 {
                            let x = self.p.x + 1.0;
                            self.hit(x);
                        }
                        if t >= BREATH_IN + BREATH_S + 0.25 {
                            d.act = 6;
                            d.act_t = 0.0;
                            d.struck = false;
                            d.charge = 0.0;
                            if !d.told {
                                d.told = true;
                                self.shout("IT'S SPENT!  hit its jaw!");
                            }
                        }
                    } else if d.act == 6 {
                        // spent: its head hangs, its jaw on the ground, and each swing at it from close by hurts it
                        d.mouth = 0.25;
                        d.claw = 0.0;
                        let near = self.p.x > d.x - WALL - if self.who == 1 { if self.p.shark > 0.0 { 3.6 } else { 2.0 } } else { 2.0 };
                        let swung = self.p.swing < SWING_HIT && self.armed();
                        if !swung {
                            d.struck = false;
                        } else if near && !d.struck && self.p.dir > 0.0 {
                            d.struck = true;
                            self.p.swing_met = true;
                            struck = true;
                        }
                        if t >= SPENT_S {
                            d.act = 0;
                            d.last = 5;
                            d.cool = 0.5 * quick;
                        }
                    } else {
                        // its claw goes up, and comes down hard: spikes of bone run along the ground at her (a double: up again
                        // and down again, a second wave far enough behind the first to land between them)
                        //  (wave i comes down at 0.78 + i × SPIKE_GAP: its claw goes up over the half second before, and down hard)
                        let i = (((t - 0.78) / SPIKE_GAP).ceil().max(0.0) as u8).min(d.n - 1);
                        let at = 0.78 + i as f32 * SPIKE_GAP;
                        let up = if i == 0 { 0.7 } else { 0.45 };
                        d.claw = if t < at - 0.08 { ((t - (at - 0.08 - up)) / up).clamp(0.0, 1.0) } else { ((at - t) / 0.08).clamp(0.0, 1.0) };
                        for w in 0..d.n {
                            let at = 0.78 + w as f32 * SPIKE_GAP;
                            if t >= at && t - dt < at {
                                self.shots.push(Shot { k: 3, x: d.x - WALL - 0.3, y: 2.0, vx: -SPIKE_V / quick, vy: 0.0, turn: 0.0, spin: 0.0, age: 0.0 });
                                self.emit(Ev::Slam);
                                self.snd(Snd::Slam);
                            }
                        }
                        if t >= 0.78 + (d.n - 1) as f32 * SPIKE_GAP + 0.47 {
                            d.act = 0;
                            d.last = 2;
                            d.cool = ([0.45, 0.35, 0.3][(ph - 1) as usize] + 0.2 * self.rng.f()) * quick;
                        }
                    }
                }
            }
            // falling to bits, then a heap
            3 => {
                d.mouth = (1.0 - d.t * 2.0).max(0.0);
                d.claw = 0.0;
                d.charge = 0.0;
                if d.t >= 1.5 && d.t - dt < 1.5 {
                    self.emit(Ev::Crumble);
                    self.snd(Snd::Crumble);
                }
                if d.t >= 3.4 {
                    d.phase = 4;
                    d.t = 0.0;
                    self.dragon = Some(d);
                    return self.beaten();
                }
            }
            _ => {}
        }
        //  (its fire took her last heart, on easy: the arena has been made again, and a whole dragon with it, which is the one to keep)
        if self.dragon.is_some() {
            return;
        }
        self.dragon = Some(d);
        if struck {
            self.dragon_hit();
        }
    }

    /// A fireball out of its mouth, to come down on the arena: the first at her, the rest where there is no lava yet and not on each other
    /// (so there is always somewhere to stand).
    fn fireball(&mut self, (sx, sy): (f32, f32), wall: f32, first: bool, ph: i32) {
        let ax = self.arena.as_ref().map_or(self.cam, |a| a.x as f32);
        let (lo, hi) = (ax + 0.8, wall - 0.5);
        let free = |x: f32, g: &Game| g.pools.iter().all(|p| (p.x - x).abs() > POOL_W + POOL_GAP) && g.shots.iter().filter(|s| s.k == 5).all(|s| (land_x(s) - x).abs() > POOL_W + POOL_GAP);
        let mut tx = if first { (self.p.x + (self.rng.f() - 0.5) * 0.6).clamp(lo, hi) } else { lo + (hi - lo) * self.rng.f() };
        if !first || !free(tx, self) {
            for _ in 0..16 {
                if free(tx, self) {
                    break;
                }
                tx = lo + (hi - lo) * self.rng.f();
            }
            if !free(tx, self) {
                return;
            }
        }
        // (where it lands: worked out from where it is going, as the shot falls; what it lands as is said by `fireball_lands`)
        //  (lobbed high, to rain down on the arena from above: never flat across at her, which would leave no time to see it coming)
        let apex = sy + [3.2, 2.9, 2.6][(ph - 1).clamp(0, 2) as usize] - if self.lap > 1 { 0.3 } else { 0.0 };
        let vy = (2.0 * SHOT_G * (apex - sy).max(0.5)).sqrt();
        let tt = (vy + (2.0 * SHOT_G * (apex - 2.0)).sqrt()) / SHOT_G;
        let vx = (tx - sx) / tt;
        self.shots.push(Shot { k: 5, x: sx, y: sy, vx, vy, turn: 0.0, spin: 0.0, age: 0.0 });
        self.snd(Snd::Fire);
    }

    /// Its lava: each pool cools and goes; while it is hot it burns her if she stands in it (not while it is just forming, or cooling).
    fn pools_step(&mut self, dt: f32) {
        for p in &mut self.pools {
            p.t += dt;
        }
        self.pools.retain(|p| p.t < p.life);
        let (hw, _) = self.size();
        let on = self.p.y < 2.15;
        let hot = self.pools.iter().find(|p| p.t > 0.04 && p.t < p.life - 0.3 && (self.p.x - p.x).abs() < p.w / 2.0 + hw * 0.5).map(|p| p.x);
        if let (true, Some(x)) = (on, hot) {
            self.hit(x);
        }
    }

    /// A bone hit back has reached its mouth, or she has hit it while it is spent: one off its life.
    fn dragon_hit(&mut self) {
        let Some(d) = self.dragon.as_mut() else { return };
        if d.phase != 2 {
            return;
        }
        let was = d.worn();
        d.hp -= 1;
        d.hurt = 0.0;
        let (hp, worn) = (d.hp, d.worn());
        let (hx, hy) = self.fly.as_ref().map_or(Self::mouth(d), |f| (f.x, f.y));
        if hp <= 0 {
            d.charge = 0.0;
            d.phase = 3;
            d.t = 0.0;
            d.act = 0;
        }
        (self.dhx, self.dhy) = (hx, hy);
        self.bonus += 100;
        self.emit(Ev::DragonHit);
        self.snd(Snd::DragonHurt);
        if hp <= 0 {
            self.bonus += 1000;
            self.shots.retain(|s| s.k == 4);
            self.pools.clear();
            self.haz.retain(|z| z.k != 5);
            self.p.inv = 6.0;
            self.shout("IT FALLS!");
        } else if worn != was {
            // (each third of its life gone, it gets angrier: it roars, and its bones come quicker)
            self.snd(Snd::Roar);
            self.shout(if worn == 2 { "IT'S ANGRY!" } else { "ONE MORE PUSH!" });
        }
    }

    /// What the dragon has thrown: it flies, falls, rolls and runs; what she swings at in front of her goes back; what touches her hurts her.
    fn shots_step(&mut self, dt: f32) {
        if self.fly.is_some() {
            return self.flight_shots(dt);
        }
        let (hw, ph) = self.size();
        let (px, py, pdir) = (self.p.x, self.p.y, self.p.dir);
        let swinging = self.armed() && self.p.swing < SWING_HIT;
        let far = if self.who == 1 { if self.p.shark > 0.0 { SLASH_BONE.1 } else { SLASH_BONE.0 } } else { 2.3 };
        let target = self.dragon.as_ref().map(Self::mouth);
        let cam = self.cam;
        let mut hit_from = None;
        let mut home = 0;
        let mut cracks = vec![];
        let mut i = self.shots.len();
        while i > 0 {
            i -= 1;
            let s = &mut self.shots[i];
            s.age += dt;
            match s.k {
                1 => {
                    s.vy -= SHOT_G * dt;
                    s.x += s.vx * dt;
                    s.y += s.vy * dt;
                    // (on the ground: it rolls on, at her)
                    if s.y <= 2.45 && s.vy < 0.0 {
                        s.y = 2.45;
                        s.k = 2;
                        s.vx = s.vx.min(-2.8).max(-5.5);
                        s.spin = s.vx * 120.0;
                    }
                }
                2 => s.x += s.vx * dt,
                3 => s.x += s.vx * dt,
                5 => {
                    s.vy -= SHOT_G * dt;
                    s.x += s.vx * dt;
                    s.y += s.vy * dt;
                    if s.y <= 2.0 && s.vy < 0.0 {
                        let x = s.x;
                        self.shots.remove(i);
                        let life = [2.5, 3.0, 3.5][self.dragon.as_ref().map_or(0, |d| d.worn() as usize - 1)];
                        self.pools.push(Pool { x, w: POOL_W, t: 0.0, life });
                        self.snd(Snd::Sizzle);
                        continue;
                    }
                }
                _ => {
                    // back into its mouth
                    if let Some((tx, ty)) = target {
                        let (dx, dy) = (tx - s.x, ty - s.y);
                        let n = dx.hypot(dy).max(0.001);
                        let step = 16.0 * dt;
                        if n <= step + 0.2 {
                            self.shots.remove(i);
                            home += 1;
                            continue;
                        }
                        s.x += dx / n * step;
                        s.y += dy / n * step;
                    }
                }
            }
            s.turn = (s.turn + s.spin * dt).rem_euclid(360.0);
            let s = &self.shots[i];
            if s.x < cam - 1.5 || s.y < -1.0 {
                self.shots.remove(i);
                continue;
            }
            if s.k == 1 || s.k == 2 {
                // swung at, in front of her: back it goes
                let reach = (s.x - px) * pdir;
                if swinging && reach > -0.5 && reach < far && s.y > py - 0.6 && s.y < py + ph + 1.5 {
                    let s = &mut self.shots[i];
                    s.k = 4;
                    s.spin = 1400.0;
                    self.p.swing_met = true;
                    cracks.push((s.x, s.y));
                    continue;
                }
                if (s.x - px).abs() < hw + 0.42 && s.y > py - 0.42 && s.y < py + ph + 0.3 {
                    let s = self.shots.remove(i);
                    cracks.push((s.x, s.y));
                    hit_from = Some(s.x + 1.0);
                    continue;
                }
            }
            // (a fireball hurts only as it drops into where it lands, the spot that glows: not passing over on the way)
            if s.k == 5 && s.vy < 0.0 && (land_x(s) - px).abs() < POOL_W / 2.0 + hw * 0.5 && s.y > py - 0.2 && s.y < py + ph + 0.18 {
                self.shots.remove(i);
                hit_from = Some(px + 1.0);
                continue;
            }
            if s.k == 3 && (s.x - px).abs() < hw + SPIKE_W && py < 2.0 + SPIKE_H {
                hit_from = Some(s.x + 1.0);
            }
        }
        for (x, y) in cracks {
            (self.hx, self.hy) = (x, y);
            self.emit(Ev::Crack);
            self.snd(Snd::Crack);
        }
        for _ in 0..home {
            self.dragon_hit();
        }
        if let Some(from) = hit_from {
            self.hit(from);
        }
    }

    /// The bone on the ground in the arena: she picks it up as she gets to it.
    fn pick_club(&mut self) {
        let Some(cx) = self.fighting().and_then(|a| a.club) else { return };
        if self.p.club || (self.p.x - cx).abs() > 0.8 || self.p.y > 3.6 {
            return;
        }
        if let Some(a) = self.arena.as_mut() {
            a.club = None;
        }
        self.club_from = cx;
        let p = &mut self.p;
        p.club = true;
        p.grab = GRAB_S;
        p.swing = 9.0;
        p.shark = 0.0;
        p.vx = 0.0;
        self.emit(Ev::Grab);
        self.snd(Snd::Grab);
        self.shout("A BONE!  X to swing");
    }

    fn eat(&mut self) {
        let (hw, ph) = self.size();
        let (px, py) = (self.p.x, self.p.y);
        let mut i = self.items.len();
        while i > 0 {
            i -= 1;
            let it = &self.items[i];
            if (it.x - px).abs() < hw + 0.5 && it.y > py - 0.5 && it.y < py + ph + 0.5 {
                let k = self.items.remove(i).k;
                match k {
                    1 => {
                        self.p.big = BIG_S;
                        self.snd(Snd::Power);
                        // (Akane: not catnip but an oni's mask; it does the same)
                        self.shout(if self.who == 1 { "ONI MASK!" } else { "CATNIP!" });
                    }
                    4 => {
                        self.p.wings = WINGS_S;
                        self.p.air = true;
                        self.snd(Snd::Power);
                        self.shout("WINGED BOOTS!  jump again in the air");
                    }
                    2 => {
                        self.p.star = STAR_S;
                        self.snd(Snd::Star);
                        self.shout("STAR!");
                    }
                    _ => {
                        self.p.shark = SHARK_S;
                        self.snd(Snd::Shark);
                        // (Akane: no shark, but a red katana, worn across her back, and her slash reaches far)
                        self.shout(if self.who == 1 { "KATANA!  your slash reaches far" } else { "SHARK!  X or click to bite" });
                    }
                }
                self.emit(Ev::Power);
            }
        }
        let mut i = self.fish.len();
        while i > 0 {
            i -= 1;
            let f = &self.fish[i];
            if (f.x - px).abs() < hw + 0.32 && f.y > py - 0.3 && f.y < py + ph + 0.3 {
                let f = self.fish.remove(i);
                self.gx = f.x;
                self.gy = f.y;
                let had = self.fish_n;
                self.streak = if self.streak_t > 0.0 { self.streak + 1 } else { 1 };
                self.streak_t = 1.2;
                if f.g {
                    self.fish_n += 5;
                    self.emit(Ev::Gold);
                    self.snd(Snd::Gold);
                    self.shout(if self.who == 1 { "SPIRIT FLAME  +5" } else { "GOLDEN FISH  +5" });
                } else {
                    self.fish_n += 1;
                    self.snd(Snd::Fish(self.streak));
                }
                // every hundred fish is one more heart to have, and it comes full (six at most: the room over the view)
                if self.fish_n / FISH_HEART > had / FISH_HEART && self.max_hearts < MAX_HEARTS {
                    self.max_hearts += 1;
                    self.hearts += 1;
                    self.emit(Ev::Healed);
                    self.snd(Snd::Star);
                    self.shout(format!("{FISH_HEART} {}  +1 HEART", if self.who == 1 { "FLAMES" } else { "FISH" }));
                }
                self.emit(Ev::Got);
            }
        }
    }

    pub fn frame(&mut self, dt: f32, h: &Hands) {
        self.card_t = if self.state == PLAY { 0.0 } else { self.card_t + dt };
        if self.demo && self.state == VICTORY && self.card_t > 3.0 {
            self.go();
        }
        if self.pop_t < 1.4 {
            self.pop_t += dt;
        }
        // a game controller's Start does what Enter does
        if let Some(g) = h.pad {
            if g.start && !self.pad_start {
                if self.state == PLAY {
                    self.pause()
                } else {
                    self.go()
                }
            }
            self.pad_start = g.start;
            if self.state != PLAY {
                self.pad_a = g.a;
            }
            if g.left || g.lx < -0.5 {
                self.pick(0);
            } else if g.right || g.lx > 0.5 {
                self.pick(1);
            }
        }
        if self.state != PLAY {
            return;
        }

        let (dir, jump) = self.hands(h);
        // in small steps, so a long frame does not carry her through a ledge
        let mut left = dt;
        while left > 0.0 && self.state == PLAY {
            let s = left.min(1.0 / 120.0);
            self.clock += s;
            self.slide(s);
            self.step(s, dir, jump);
            if self.state == PLAY {
                self.foes_step(s, h.high);
            }
            left -= s;
        }
        if self.state != PLAY {
            return;
        }
        let p = &mut self.p;
        p.inv = (p.inv - dt).max(0.0);
        p.hurt = (p.hurt - dt).max(0.0);
        p.big = (p.big - dt).max(0.0);
        p.star = (p.star - dt).max(0.0);
        p.shark = (p.shark - dt).max(0.0);
        p.wings = (p.wings - dt).max(0.0);
        p.bite = (p.bite - dt).max(0.0);
        p.bite_cd = (p.bite_cd - dt).max(0.0);
        p.chomp += dt;
        p.swing += dt;
        p.swing_cd = (p.swing_cd - dt).max(0.0);
        // (Akane's cut is over: one that met something can be followed at once; one that met nothing leaves her open, and ends her streak)
        if p.swing_live && p.swing >= SWING_HIT {
            p.swing_live = false;
            if p.swing_met {
                p.swing_cd = 0.0;
            } else {
                //  (in the air it is quicker: there is more to keep an eye on)
                p.swing_cd = if self.fly.is_some() { SWING_MISS * 0.45 } else { SWING_MISS };
                self.combo = 0;
            }
        }
        p.grab = (p.grab - dt).max(0.0);
        self.streak_t = (self.streak_t - dt).max(0.0);
        self.ground_things();
        if self.state != PLAY {
            return;
        }
        self.falls_step(dt);
        if self.state != PLAY {
            return;
        }
        self.drops_step(dt);
        if self.state != PLAY {
            return;
        }
        self.dragon_step(dt);
        self.pools_step(dt);
        if self.state != PLAY {
            return;
        }
        self.shots_step(dt);
        if self.state != PLAY {
            return;
        }
        self.eat();
        self.pick_club();
        // a heart lost comes back, slowly
        if self.hearts < self.max_hearts {
            self.regen += dt / REGEN_S;
            if self.regen >= 1.0 {
                self.regen = 0.0;
                self.hearts += 1;
                self.emit(Ev::Healed);
                self.snd(Snd::Heal);
            }
        }
        let land = self.biome(self.p.x);
        if land != self.bio {
            self.bio = land;
            self.gust = 0.0;
            self.gust_in = 3.5;
            self.shout(LAND_NAMES[land as usize]);
            self.snd(Snd::Mark);
            self.emit(Ev::Music);
        }

        // the desert's wind: a gust of two seconds and a half, then six to twelve of calm
        if self.bio == 2 {
            if self.gust > 0.0 {
                self.gust -= dt;
            } else {
                self.gust_in -= dt;
                if self.gust_in <= 0.0 {
                    self.gust = 2.6;
                    self.gust_in = 6.0 + 6.0 * (self.clock * 0.618).fract();
                    self.shout("WIND!");
                    self.snd(Snd::Wind);
                }
            }
        } else {
            self.gust = 0.0;
        }
        self.wind = approach(self.wind, if self.gust > 0.0 { 1.0 } else { 0.0 }, 2.5 * dt);

        // the view follows her, and never goes back (and stops at the dragon's arena, with its start at the left edge, until it is beaten)
        let mut want = self.p.x - 6.0;
        if let Some(a) = self.fighting() {
            want = want.min(a.x as f32);
        }
        if want > self.cam {
            self.cam += (want - self.cam) * (1.0 - (-dt * 9.0).exp());
        }
        if self.p.x > self.far {
            let before = fl((self.far - START) / 100.0);
            self.far = self.p.x;
            let now = fl((self.far - START) / 100.0);
            if now > before {
                self.shout(format!("{} m", now * 100));
                self.snd(Snd::Mark);
            }
            // (for Akane it is always night)
            self.nite = if self.who == 1 { 1.0 } else { 0.5 - 0.5 * ((self.far - START) / 240.0 * std::f32::consts::TAU).cos() };
        }
        self.extend();
        self.forget();
    }

    /// The critters in sight, eight at most.
    pub fn foes_seen(&self) -> impl Iterator<Item = &Foe> {
        let cam = self.cam;
        self.foes.iter().filter(move |e| e.x > cam - 1.5 && e.x < cam + VW + 1.5 && !e.gone).take(SLOTS)
    }
    pub fn bigt(&self) -> f32 {
        self.p.big / BIG_S
    }
    pub fn start(&self) -> f32 {
        self.p.star / STAR_S
    }
    pub fn wingt(&self) -> f32 {
        self.p.wings / WINGS_S
    }
    pub fn sharkt(&self) -> f32 {
        self.p.shark / SHARK_S
    }
    pub fn bt(&self) -> f32 {
        (self.p.chomp / 0.6).min(1.0)
    }

    /// A test's: the game plays itself ($PEEK_DEMO). 2: with catnip and a star just ahead; 3: with the lands 70 m long; 4: standing still among
    /// the things in the way; 5: a shark and two critters just ahead; 6, 7, 8, 9, 0: starting in the ice, the desert, the cave, the city, the
    /// wasteland; n: standing still among the newer critters and things in the way; b: just before the Bone Dragon; e: the same, the second time round and the dragon nearly beaten (to see the end); f: at it, a third of its life gone, and she
    /// has hearts to spare (to see all it does). With
    /// $PEEK_LAND=0..5, any of them in that land.
    pub fn demo(&mut self, v: char, land: Option<i32>) {
        if v == 'b' || v == 'e' || v == 'f' {
            self.land0 = 7;
        }
        if v == '3' {
            self.zone = 70.0;
        }
        if ('6'..='9').contains(&v) {
            self.land0 = v as i32 - '5' as i32;
        }
        if v == '0' {
            self.land0 = 5;
        }
        // ($PEEK_LAND=0..5: whichever it is, in that land)
        if let Some(l) = land.filter(|l| (0..=5).contains(l)) {
            self.land0 = l;
        }
        self.demo = true;
        self.muted = true; // a test is not to be heard
        self.new_game();
        if v == '5' {
            let id = self.next_id();
            self.items = vec![Item { id, x: START + 3.0, y: 3.0, k: 3 }];
            self.next_item = START + 60.0;
            for (i, ex) in [START + 7.5, START + 10.5].into_iter().enumerate() {
                let id = self.next_id();
                self.foes.push(Foe { id, k: i as u8 + 1, x: ex, y: 2.0, base: 2.0, dir: -1.0, lo: ex - 0.6, hi: ex + 0.6, t: 0.0, land: 0, dead: None, gone: false, caught: false, fast: 1.0 , ward: false});
            }
        }
        if v == '4' {
            self.still = true;
            let b = self.bio;
            let z = |id, k, x, w| Haz { id, k, x: START + x, y: 2.0, w, b, t: -1.0, fy: FALL_FROM, broke: 0.0 };
            self.haz = vec![z(901, 1, 1.5, 2.2), z(902, 2, 5.5, 0.0), z(903, 3, 8.0, 0.0), z(904, 4, 10.5, 0.0), z(905, 2, 12.5, 0.0)];
            let g = &mut self.ground[0];
            g.lx = START + 1.5 - g.x as f32;
            g.lw = 2.2;
            g.deco = false;
        }
        if v == 'n' {
            // (the newer things, all in sight at once, and she stands still among them)
            self.still = true;
            let land = self.bio;
            for (k, x) in [(4u8, 3.0), (5, 6.0), (6, 9.5)] {
                let ex = START + x;
                self.foe(k, ex, 2.0, -1.0, ex - 1.0, ex + 1.0, land);
            }
            self.hazard(5, START + 1.6, 2.0, 0.0);
            self.hazard(5, START + 11.5, 2.0, 0.0);
            self.hazard(6, START + 7.8, 2.0, 0.0);
            self.crumbler(START + 3.0, 5.2, 3.0);
            self.plats.last_mut().unwrap().t = 0.3;
        }
        if v == 'f' {
            self.hearts = 99;
            if let Some(d) = self.dragon.as_mut() {
                d.hp = d.max * 13 / 20;
            }
        }
        if v == 'e' {
            self.lap = 2;
            if let Some(d) = self.dragon.as_mut() {
                d.hp = 2;
            }
        }
        if v == '2' {
            let (a, b) = (self.next_id(), self.next_id());
            self.items = vec![Item { id: a, x: START + 6.5, y: 3.0, k: 1 }, Item { id: b, x: START + 14.5, y: 3.0, k: 2 }];
            let id = self.next_id();
            self.items.push(Item { id, x: START + 3.0, y: 3.0, k: 4 });
            self.items.sort_by(|a, b| a.x.total_cmp(&b.x));
            self.next_item = START + 60.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(g: &mut Game, s: &str) {
        for ch in s.chars() {
            g.key_down(&ch.to_string());
        }
    }

    #[test]
    fn the_password_starts_a_run_at_the_dragon_that_keeps_no_bests() {
        let mut g = Game::new(7);
        assert_eq!(g.state, TITLE);
        typed(&mut g, PASSWORD);
        assert_eq!(g.state, PLAY);
        assert!(g.cheat);
        assert!(g.lapn(g.p.x) >= 7, "it starts at the dragon");
        // started over: still at the dragon
        g.key_down("r");
        assert!(g.lapn(g.p.x) >= 7);
        // a game over keeps no best
        g.game_over();
        assert!(!g.newbest);
        assert_eq!(g.best, 0);
    }

    #[test]
    fn a_run_left_unfinished_still_keeps_its_best_score() {
        // started over with R
        let mut g = Game::new(7);
        g.new_game();
        g.fish_n = 50;
        let s = g.score();
        assert!(s > 0);
        g.events.clear();
        g.key_down("r");
        assert_eq!(g.best, s);
        assert!(g.events.iter().any(|e| matches!(e, Ev::Save)));
        // left part way, as when the window is closed: a lower score changes nothing, a higher one is kept
        g.events.clear();
        g.fish_n = 1;
        g.keep_best();
        assert_eq!(g.best, s);
        assert!(g.events.is_empty());
        g.fish_n = 60;
        let s = g.score();
        g.keep_best();
        assert_eq!(g.best, s);
        // the password, typed part way through an honest run: that run's score is kept, the password's is not
        g.fish_n = 70;
        let s = g.score();
        typed(&mut g, PASSWORD);
        assert!(g.cheat);
        assert_eq!(g.best, s);
        g.fish_n = 5000;
        g.key_down("r");
        assert_eq!(g.best, s);
    }

    #[test]
    fn easy_mode_keeps_its_best_score_each_time_her_hearts_run_out() {
        let mut g = Game::new(7);
        g.easy = true;
        g.new_game();
        g.fish_n = 50;
        let s = g.score();
        g.hearts = 1;
        g.events.clear();
        g.lose_heart();
        assert_eq!(g.state, PLAY);
        assert_eq!(g.best, s);
        assert!(g.events.iter().any(|e| matches!(e, Ev::Save)));
        // the run goes on, and is still the best there has been when it ends on the very same score
        assert!(g.is_best());
        // a new run that comes to the same score is not
        g.new_game();
        g.fish_n = 50;
        assert_eq!(g.score(), s);
        assert!(!g.is_best());
    }

    #[test]
    fn a_run_that_skips_lands_sets_no_bests() {
        let mut g = Game::new(7);
        g.new_game();
        g.fish_n = 50;
        let s = g.score();
        typed(&mut g, "nya");
        assert_eq!(g.best, s, "what she did before it counts");
        g.fish_n = 5000;
        g.lap = 2;
        g.clock = 90.0;
        g.beaten();
        assert_eq!(g.state, WON);
        assert_eq!(g.best, s);
        assert_eq!(g.best_time, 0.0);
        assert!(!g.newbest && !g.newbest_time);
        // the next run is an honest one again
        g.new_game();
        assert!(!g.cheat);
    }

    #[test]
    fn a_pause_keeps_the_score() {
        let mut g = Game::new(7);
        g.new_game();
        g.fish_n = 50;
        g.pause();
        assert_eq!(g.best, g.score());
        g.go();
        g.game_over();
        assert!(g.newbest);
    }

    #[test]
    fn the_dragon_breathes_no_fire_while_its_lava_is_still_on_the_ground() {
        let mut fires = 0;
        for seed in 1..6 {
            let mut g = Game::new(seed);
            g.demo('b', None);
            let mut was = 0;
            for _ in 0..(60 * 60) {
                g.frame(1.0 / 60.0, &Hands::default());
                let Some(d) = g.dragon.as_ref().filter(|d| d.phase == 2) else { continue };
                //  (as it starts on fire: nothing of the last should be left)
                if d.act == 3 && was != 3 {
                    fires += 1;
                    assert!(g.pools.is_empty() && !g.shots.iter().any(|s| s.k == 5), "it starts on fire with lava still out");
                }
                was = d.act;
            }
        }
        assert!(fires > 5, "it does still breathe fire ({fires} times)");
    }

    #[test]
    fn akanes_swing_at_nothing_leaves_her_open_and_ends_her_streak() {
        let mut g = Game::new(7);
        g.who = 1;
        g.key_down("Return");
        assert_eq!(g.state, PLAY);
        g.foes.clear();
        g.combo = 3;
        g.swing();
        for _ in 0..20 {
            g.frame(1.0 / 60.0, &Hands::default());
            g.foes.clear();
        }
        assert_eq!(g.combo, 0, "a miss ends the streak");
        assert!(g.spent() > 0.0, "and she waits");
        let was = g.p.swing;
        g.swing();
        assert!(g.p.swing >= was, "no swing while she waits");
        for _ in 0..40 {
            g.frame(1.0 / 60.0, &Hands::default());
            g.foes.clear();
        }
        g.swing();
        assert_eq!(g.p.swing, 0.0, "and then she can again");
    }

    /// A run with nothing in it but what a test puts there.
    fn bare() -> Game {
        let mut g = Game::new(7);
        g.key_down("Return");
        assert_eq!(g.state, PLAY);
        g.foes.clear();
        g.haz.clear();
        g.plats.clear();
        g
    }
    fn run(g: &mut Game, frames: usize) {
        for _ in 0..frames {
            g.frame(1.0 / 60.0, &Hands::default());
        }
    }

    #[test]
    fn out_of_a_pit_at_the_left_of_the_view_she_floats_to_ground_and_falls_in_no_more() {
        let mut g = bare();
        // (the view has gone on: where she last stood is behind it, and its left edge is over a pit)
        let c = fl(g.p.x);
        for d in 0..3 {
            g.cols.insert(c + d, 0);
        }
        g.cam = c as f32 - 0.3;
        g.p.safe_x = g.cam - 3.0;
        g.p.x = c as f32 + 1.0;
        g.p.y = -3.0;
        g.p.on = false;
        g.p.big = 5.0;
        run(&mut g, 2);
        assert_eq!(g.hearts, 2);
        assert_eq!(g.p.big, 0.0, "catnip's size and speed are lost with the fall");
        assert!(g.p.bubble > 0.0 && g.p.y > 3.0 && g.top(fl(g.p.x)) > 0.0, "in a bubble, over ground: {} {}", g.p.x, g.p.y);
        let y = g.p.y;
        run(&mut g, 60);
        assert!(g.p.bubble > 0.0 && (g.p.y - y).abs() < 0.4, "it floats a second");
        run(&mut g, 240);
        assert!(g.hearts == 2 && g.p.on && g.p.bubble == 0.0, "let down on the ground, once: {} hearts", g.hearts);
    }

    #[test]
    fn what_falls_from_above_costs_a_heart_under_it_and_nothing_beside_it() {
        let mut g = bare();
        let x = g.p.x;
        g.hazard(5, x, 2.0, 0.0);
        run(&mut g, 120);
        assert_eq!(g.hearts, 2, "she stood under it");
        assert!(g.haz.is_empty(), "and it is gone");
        let mut g = bare();
        let x = g.p.x;
        g.hazard(5, x + 2.0, 2.0, 0.0);
        run(&mut g, 120);
        assert_eq!(g.hearts, 3, "she stood beside it");
        assert!(g.haz.is_empty());
    }

    #[test]
    fn a_ledge_that_crumbles_holds_a_moment_then_drops_her_and_comes_back() {
        let mut g = bare();
        let x = g.p.x;
        g.crumbler(x - 1.0, 4.0, 2.0);
        g.p.y = 4.5;
        g.p.on = false;
        run(&mut g, 20);
        assert_eq!(g.p.y, 4.0, "it holds her");
        run(&mut g, 60);
        assert_eq!(g.p.y, 2.0, "then it does not");
        assert!(g.plats[0].t >= CRUMBLE_S);
        run(&mut g, 240);
        assert_eq!(g.plats[0].t, 0.0, "and it is there again");
    }

    #[test]
    fn a_burr_cannot_be_landed_on_as_a_dust_bunny_can() {
        for (k, hearts) in [(6u8, 2), (1, 3)] {
            let mut g = bare();
            let x = g.p.x;
            g.foe(k, x, 2.0, 1.0, x, x, 0);
            g.p.y = 4.0;
            g.p.on = false;
            run(&mut g, 30);
            assert_eq!(g.hearts, hearts, "kind {k}");
        }
    }

    #[test]
    fn a_llama_spits_at_her_and_its_drop_hurts_one_who_stands_still() {
        let mut g = bare();
        let x = g.p.x;
        g.foe(5, x + 5.0, 2.0, -1.0, x + 5.0, x + 5.0, 0);
        run(&mut g, 60 * 5);
        assert!(g.hearts < 3, "she stood where it aimed");
    }

    #[test]
    fn every_land_can_be_made_a_long_way_with_all_that_is_new_in_it() {
        let (mut bats, mut llamas, mut burrs, mut falls, mut leaps, mut crumbles) = (0, 0, 0, 0, 0, 0);
        for seed in 1..40 {
            let mut g = Game::new(seed);
            g.who = (seed % 2) as u8;
            g.key_down("Return");
            // (she is carried along, and nothing can hurt her: only the making of the level is tried)
            for _ in 0..2500 {
                if g.fighting().is_some() {
                    break;
                }
                g.p.inv = 9.0;
                g.p.x += 2.0;
                g.p.y = 8.0;
                g.p.vy = 0.0;
                g.cam = g.p.x - 6.0;
                g.extend();
                bats += g.foes.iter().filter(|e| e.k == 4).count();
                llamas += g.foes.iter().filter(|e| e.k == 5).count();
                burrs += g.foes.iter().filter(|e| e.k == 6).count();
                assert!(!g.foes.iter().any(|e| e.k == 6 && e.ward), "a burr is never warded");
                falls += g.haz.iter().filter(|z| z.k == 5).count();
                leaps += g.haz.iter().filter(|z| z.k == 6).count();
                crumbles += g.plats.iter().filter(|l| l.k == 2).count();
                g.forget();
            }
        }
        assert!(bats > 0 && llamas > 0 && burrs > 0 && falls > 0 && leaps > 0 && crumbles > 0, "{bats} {llamas} {burrs} {falls} {leaps} {crumbles}");
    }

    /// How many ledges there are in a hundred tiles of each land, over many runs.
    fn ledges_in_a_hundred() -> [f32; 6] {
        let (mut n, mut far) = ([0.0; 6], [0.0; 6]);
        for seed in 1..60 {
            let mut g = Game::new(seed);
            g.key_down("Return");
            let mut seen = std::collections::HashSet::new();
            for _ in 0..2500 {
                if g.fighting().is_some() {
                    break;
                }
                g.p.x += 2.0;
                g.cam = g.p.x - 6.0;
                g.extend();
                far[g.biome(g.p.x) as usize] += 2.0;
                for l in &g.plats {
                    if seen.insert(l.id) {
                        n[g.biome(l.x) as usize] += 1.0;
                    }
                }
                g.forget();
            }
        }
        std::array::from_fn(|i| 100.0 * n[i] / far[i])
    }

    #[test]
    fn down_drops_her_through_one_ledge_and_never_through_the_ground() {
        let mut g = bare();
        let x = g.p.x;
        for y in [4.1, 6.2] {
            g.plat(x - 2.0, y, 4.0);
        }
        g.p.y = 6.2;
        run(&mut g, 5);
        assert_eq!((g.p.y, g.p.on), (6.2, true), "she stands on the upper one");
        for want in [4.1, 2.0, 2.0] {
            g.key_down("Down");
            run(&mut g, 60);
            assert_eq!((g.p.y, g.p.on), (want, true));
        }
    }

    #[test]
    fn the_meadow_has_next_to_no_ledges() {
        let n = ledges_in_a_hundred();
        println!("ledges in a hundred tiles: {n:.1?}");
        assert!(n[0] < 0.8, "{n:?}");
        assert!(n[1..].iter().all(|k| *k > 1.0), "and the others still have some: {n:?}");
    }

    /// Where she can stand in what has been laid: each run of ground, each ledge, as (from, to, top).
    fn stands(g: &Game) -> Vec<(f32, f32, f32)> {
        let mut out: Vec<(f32, f32, f32)> = g.ground.iter().map(|r| (r.x as f32, (r.x + r.w) as f32, r.h as f32)).collect();
        //  (one that slides goes from one end of its way to the other)
        out.extend(g.plats.iter().map(|l| if l.k == 1 { (l.a, l.b, l.y) } else { (l.x, l.x + l.w, l.y) }));
        out
    }

    #[test]
    fn every_stretch_drawn_by_hand_can_be_crossed_with_an_ordinary_jump() {
        //  (how far she gets, landing `up` higher than she left: with a sixth of it to spare, and never the last bit of her height)
        let reach = |up: f32| {
            let top = JUMP * JUMP / (2.0 * GRAV);
            (up < top - 0.35).then(|| MAXV * (JUMP + (JUMP * JUMP - 2.0 * GRAV * up).max(0.0).sqrt()) / GRAV * 0.84)
        };
        let mut bad: Vec<String> = vec![];
        for (land, all) in crate::pieces::PIECES.iter().enumerate() {
            for (n, rows) in all.iter().enumerate() {
                let mut g = bare();
                let x0 = g.gen_x as f32;
                g.lay(rows, land as u8);
                let s = stands(&g);
                let mut on: Vec<bool> = s.iter().map(|a| a.1 <= x0 + 0.01).collect();
                loop {
                    let mut more = false;
                    for i in 0..s.len() {
                        if !on[i] {
                            continue;
                        }
                        for j in 0..s.len() {
                            if on[j] || s[j].1 < s[i].0 {
                                continue;
                            }
                            let gap = (s[j].0 - s[i].1).max(0.0);
                            //  (nothing taller than she can clear stands between)
                            let wall = s[..g.ground.len()].iter().filter(|w| w.0 >= s[i].1 - 0.01 && w.1 <= s[j].0 + 0.01).map(|w| w.2).fold(-9.0, f32::max);
                            //  (off a cushion on this ground, higher: that is what it is there for)
                            let flung = g.haz.iter().any(|z| z.k == 3 && z.x > s[i].0 && z.x < s[i].1 && z.x > s[j].0 - 3.0 && z.x < s[j].1 + 3.0 && s[j].2 - s[i].2 < 21.0 * 21.0 / (2.0 * GRAV) - 0.3);
                            if flung || reach(s[j].2 - s[i].2).is_some_and(|r| gap <= r) && reach(wall - s[i].2).is_some() {
                                on[j] = true;
                                more = true;
                            }
                        }
                    }
                    if !more {
                        break;
                    }
                }
                bad.extend(on.iter().enumerate().filter(|(_, ok)| !**ok).map(|(i, _)| format!("land {land}, stretch {n}: {:?} from {x0}", s[i])));
                bad.extend(g.foes.iter().filter(|e| e.k != 4 && g.top(fl(e.x)) <= 0.0).map(|e| format!("land {land}, stretch {n}: a critter over a pit at {}", e.x)));
            }
        }
        assert!(bad.is_empty(), "cannot be reached:\n{}", bad.join("\n"));
    }

    #[test]
    fn winged_boots_give_one_more_jump_in_the_air_and_no_more() {
        let up = |wings: f32, presses: usize| {
            let mut g = bare();
            g.p.wings = wings;
            let h = Hands { jump: true, ..Hands::default() };
            let (mut high, mut n) = (0.0f32, 0);
            for i in 0..150 {
                if i % 18 == 1 && n < presses {
                    g.p.buf = 0.05;
                    n += 1;
                }
                g.frame(1.0 / 60.0, &h);
                high = high.max(g.p.y);
            }
            high
        };
        let (one, two, three) = (up(9.0, 1), up(9.0, 2), up(9.0, 3));
        assert!((up(0.0, 2) - one).abs() < 0.2, "without them there is only the one");
        assert!(two > one + 1.2, "{one} {two}");
        assert!((three - two).abs() < 0.2, "and never a third: {two} {three}");
    }

    #[test]
    fn the_dragons_breath_burns_all_but_the_far_end_and_there_are_no_ledges_there() {
        //  (standing near it; standing at the far end; and running back there from its very chin once the ground glows)
        for (from, dir, hearts) in [(5.0, false, 2), (1.2, false, 3), (DRAGON_AT - WALL - HW, true, 3)] {
            let mut g = Game::new(5);
            g.warp = true;
            g.new_game();
            run_to_dragon(&mut g);
            let ax = g.arena.as_ref().unwrap().x as f32;
            assert!(!g.plats.iter().any(|l| l.x > ax - 1.0), "no ledges over the arena");
            {
                let d = g.dragon.as_mut().unwrap();
                d.phase = 2;
                d.hp = 5;
                d.act = 5;
                d.act_t = 0.0;
            }
            //  (she has the bone already: she would stop to pick it up)
            g.arena.as_mut().unwrap().club = None;
            g.p.club = true;
            g.cam = ax;
            g.hearts = 3;
            g.p.inv = 0.0;
            g.p.x = ax + from;
            g.p.y = 2.0;
            g.p.on = true;
            g.p.vy = 0.0;
            //  (half a second to see it)
            run(&mut g, 30);
            for _ in 0..((BREATH_IN + BREATH_S - 0.5) * 60.0) as usize {
                g.frame(1.0 / 60.0, &Hands { left: dir, ..Hands::default() });
            }
            assert_eq!(g.hearts, hearts, "from {from}");
            run(&mut g, 30);
            assert_eq!(g.dragon.as_ref().unwrap().act, 6, "and then it is spent");
        }
    }
    /// Akane at the dragon, `who` playing: how long it took, how many hearts it cost, and whether she won.
    fn fly_out(seed: u64, idle: bool, lap: i32) -> (f32, i32, bool, Vec<u8>) {
        let mut g = Game::new(seed);
        g.who = 1;
        g.demo('b', None);
        g.lap = lap as _;
        run_to_dragon(&mut g);
        g.hearts = 99;
        g.max_hearts = 99;
        let (mut t, mut seen) = (0.0, vec![]);
        while t < 240.0 && g.state == PLAY {
            if idle {
                g.demo = false;
            }
            g.frame(1.0 / 60.0, &Hands::default());
            t += 1.0 / 60.0;
            if let Some(d) = g.dragon.as_ref().filter(|d| d.phase == 2 && !seen.contains(&d.act)) {
                seen.push(d.act);
            }
            assert!(g.p.x.is_finite() && g.p.y > -0.1 && g.p.y < 9.0, "{} {}", g.p.x, g.p.y);
        }
        (t, 99 - g.hearts, g.state == VICTORY || g.state == WON, seen)
    }

    #[test]
    fn akane_fights_the_dragon_in_the_air_and_can_win() {
        let mut cost = 0;
        for seed in 1..=12 {
            let (t, hearts, won, seen) = fly_out(seed, false, 1 + (seed % 2) as i32);
            println!("fly {seed}: {t:.0} s, {hearts} hearts, won {won}, {seen:?}");
            assert!(won, "seed {seed}: not beaten in {t} s");
            assert!(seen.len() >= 8, "it does all it can: {seen:?}");
            cost += hearts;
        }
        println!("fly mean cost {}", cost as f32 / 12.0);
        //  (doing nothing is not a way through)
        let (t, hearts, won, _) = fly_out(3, true, 1);
        println!("fly idle: {t:.0} s, {hearts} hearts, won {won}");
        assert!(!won && hearts > 10);
    }

    #[test]
    fn on_easy_her_last_heart_lost_in_the_air_starts_the_fight_again_on_the_ground() {
        let mut g = Game::new(9);
        g.who = 1;
        g.easy = true;
        g.warp = true;
        g.new_game();
        run_to_dragon(&mut g);
        run(&mut g, 60 * 6);
        assert!(g.airborne() && g.dragon.as_ref().is_some_and(|d| d.phase == 2));
        //  (with her last heart, in the way of its beam; and then of its flight across the view)
        for act in [flight::BEAM, flight::DASH] {
            for _ in 0..60 * 20 {
                if g.airborne() && g.dragon.as_ref().is_some_and(|d| d.phase == 2) {
                    break;
                }
                if !g.airborne() {
                    g.p.x = g.p.x.max(g.arena.as_ref().unwrap().x as f32 + 6.5);
                }
                g.frame(1.0 / 60.0, &Hands::default());
            }
            g.hearts = 1;
            g.p.inv = 0.0;
            {
                let d = g.dragon.as_mut().unwrap();
                (d.act, d.act_t, d.hp) = (act, 0.0, 7);
            }
            g.shots.clear();
            g.fly.as_mut().unwrap().lane = g.p.y;
            for _ in 0..60 * 4 {
                g.frame(1.0 / 60.0, &Hands::default());
                if g.fly.is_none() {
                    break;
                }
            }
            assert_eq!(g.state, PLAY);
            assert!(g.fly.is_none(), "she is on the ground again after {act}");
            let d = g.dragon.as_ref().unwrap();
            assert_eq!((d.phase, d.hp), (0, FLYING_HP), "and the dragon is whole, and under it");
            assert_eq!(g.hearts, g.max_hearts);
        }
    }

    /// She is put where the fight starts.
    fn run_to_dragon(g: &mut Game) {
        for _ in 0..200 {
            if g.fighting().is_some() {
                break;
            }
            g.cam += 5.0;
            g.extend();
        }
        let ax = g.arena.as_ref().expect("an arena").x as f32;
        g.cam = ax;
        g.p.x = ax + 4.0;
        g.p.y = 2.0;
        g.p.on = true;
        g.foes.clear();
        g.haz.clear();
    }

    #[test]
    fn without_the_password_a_run_starts_in_the_meadow() {
        let mut g = Game::new(7);
        typed(&mut g, "bone");
        g.key_down("Return");
        assert_eq!(g.state, PLAY);
        assert!(!g.cheat);
        assert_eq!(g.lapn(g.p.x), 0);
    }
}

/// Where a fireball will come down on the ground (height 2), from where it is and how it is going.
fn land_x(s: &Shot) -> f32 {
    let tl = (s.vy + (s.vy * s.vy + 2.0 * SHOT_G * (s.y - 2.0).max(0.0)).sqrt()) / SHOT_G;
    s.x + s.vx * tl
}
