# First Principles

A physics game. You are stranded on a block planet, beside an ancient road whose machines are
asleep, and wake the skiff they left on its slipway, part by part; every part is earned by doing the
physics it depends on.
Measure the world, work out the values, commit, and see whether the world agrees.
The ship's computer, Vernier, can explain anything and touch nothing.

This repository holds the design and a playable slice: tier 1's first two chapters, 1.1 The Pale Road
(kinematics: a tutorial and four puzzles) and 1.2 First Light (circuits: five puzzles). Both are open
from the start, in any order.

![A test in progress](docs/screenshots/test.png)

Each station starts with an experiment to try before any calculation. You guess what will happen,
then watch: a block dropped and a block fired sideways reach the water together. What you see
writes the matching page of your handbook (H), and the stations point you to the pages they need.

![The channel's experiment: guess, then watch](docs/screenshots/experiment.png)

Each handbook page shows its idea in a short looping picture set on Earth: a cyclist past distance
posts, an apple dropped from a balcony, two kicks landing on one flag. Pause and replay are under it.
An optional quiz checks the page has sunk in. Answer every question right and the page gets a tick.
The quizzes change nothing in the world.

![The Free fall page: its relation, an apple dropped on Earth, and the quiz under it](docs/screenshots/handbook.png)

## Run

Needs Rust 1.97.1 or newer. The first build takes a while (the engine is large).

```bash
cargo run -p game
```

The game opens on the title menu, with the intro playing behind it: how the castaway's ship broke up
and came down, seen from orbit, over the mainland and on the island. Start (or Enter or Space) begins.

![The title menu, with the intro in orbit behind it](docs/screenshots/intro.png)

WASD move · Shift run · Space jump · right-drag or arrow keys look · scroll zoom ·
E use a station (E or Esc leaves) · F pick up, put down or drop · R measure once with the ruler ·
V measure volts and amperes with the meter · N notebook and calculator · H handbook · T (or click the eye) Vernier · M mute audio · F1 controls ·
Esc close panel or pause. N, H and T expand and reduce panels that stay on screen.

The road's machines sleep at the start. Each pass wakes the next one: a light runs up the road's
quartz to it, it stirs (a gate opens, a ramp of steps rises, a beam reaches across the strait), and
its own console and lamp light with it. E or Esc skips the scene.

![The first pass wakes the way: the light has run up the road's quartz, the stone gate opens in a burst of its light, and the cart rolls on to the haul track](docs/screenshots/waking.png)

Some things are done with your hands. The supply rail's cart will not run until you have carried its
block onto it. On the haul track the road builders' crawler walks at one steady speed you can only
measure: time it between two posts, then set the haul cart's speed so it catches the crawler on the
transfer marker. At the sea-cliff quarry you can pick up quarry stones and drop them off either
orange lip (the 1 m step beside the console or the deep sea-cliff rim over the cove) while Vernier's
stopwatch times each fall. At the channel between the islands the launcher's dial only turns within a band, too
slow for the bare ledge: work out how high it must stand, carry the builders' stone blocks into the jack frame
under it (one metre each), then set the speed for the height you built.

![Five blocks in the jack frame raise the ledge launcher five metres](docs/screenshots/crates.png)

### First Light

The road's second branch starts at the old pile near the wreck and brings the skiff its power. Its stone carries a
current that nobody has a table for: read the voltage and the current of a short sample with the meter,
measure it with the ruler, and the long bar beside it follows. The harbour lamp, the break
in the line, the ship's own cells and the lamp stand each build on that. Cable, cells, copper bars and
a fuse are carried and fitted by hand, and the current shows as motes drifting round whatever loop
you have closed.

![The lamp stand burning at night, with the cable over the break behind it and the light gone on under the bay to the skiff](docs/screenshots/first_light.png)

The day goes with it. Each of the chapter's five puzzles moves the light a step on, from afternoon
through sunset to a bright night.

![Three runs of cable laid over the break at sunset](docs/screenshots/sunset.png)

Off the road, two machines wake nothing and ask for no calculation: a beam to balance, and a lamp to
match by trying stones in its sockets, one change at a time.

Progress is saved across three slots (`saves/slot1.ron` to `slot3.ron`), manageable from the title
menu. Delete a slot to start over on a new planet (new numbers).

### Vernier

Vernier, the ship's computer, is the eye in the lower left: or what is left of it on the island, a
backup whose core lies in the main hull across the strait. The builders' skiff, woken in tier 1, is how
the two of you get there. Vernier points at what to do next with a beam of light, says why each station
matters, comments on your tests and, now and then, on where you are, with or without a language model.
When it has something to say it comes forward to the bottom centre of the screen, and goes back to
its corner after.

![Vernier speaks up after a shot that struck the ridge](docs/screenshots/vernier.png)

To talk to it, copy `settings.example.toml` to `settings.toml`, fill in a service and model, and set the environment
variable it names. No model vendor is built in; see [docs/tutor.md](docs/tutor.md).

The same file sets the graphics (`quality = "low"` for integrated graphics or `"high"` for ambient
occlusion, sharper shadows and a finer edge filter under `[graphics]`) and audio volumes (`[audio]`,
also adjustable in the title and pause menus).

## Test

```bash
cargo test --workspace
```

Seven scripted runs drive the real game and fail loudly if something is off:

```bash
GAME_SCRIPT=tour GAME_SEED=7 GAME_SAVE=/tmp/fp-tour.ron cargo run -p game
```

```bash
GAME_SCRIPT=walk GAME_SEED=7 GAME_SAVE=/tmp/fp-walk.ron cargo run -p game
```

```bash
GAME_SCRIPT=intro GAME_SEED=7 GAME_SAVE=/tmp/fp-intro.ron cargo run -p game
```

```bash
GAME_SCRIPT=pose GAME_SEED=7 GAME_SAVE=/tmp/fp-pose.ron cargo run -p game
```

```bash
GAME_SCRIPT=way GAME_SEED=7 GAME_SAVE=/tmp/fp-way.ron cargo run -p game
```

```bash
GAME_SCRIPT=beam GAME_SEED=7 GAME_SAVE=/tmp/fp-beam.ron cargo run -p game
```

```bash
GAME_SCRIPT=light GAME_SEED=7 GAME_SAVE=/tmp/fp-light.ron cargo run -p game
```

`tour` plays chapter 1.1 with the expressions a player would type, loads the rail cart, times the
crawler and catches it (once too soon, once on the marker), drops quarry stones from the low step
and the sea-cliff rim to time them, photographs each handbook page as it is found and answers the
Free fall page's quiz (once wrong, then right), carries the ledge's blocks into the jack frame, and writes
screenshots to `shots/`;
`walk` drives the avatar by key presses over steps, a drop and a jump; `intro` photographs the intro,
presses Start and checks that the game takes over; `pose` films the avatar's animations up close
(standing, walking, running, jumping, carrying a block, at a console, watching a test, a miss and a
pass); `way` photographs each of the way's machines asleep in a new game, then with every puzzle
solved; `beam` plays the side-machine off the road, carrying a block onto it, releasing it short and
then level for each of its loads, and photographs it waking and its handbook page; `light` plays chapter 1.2 the same way, with the meter,
the ruler and everything that is fitted by hand, then the matching lamp. All but `intro` press Start
first. `GAME_WINDOW=960` draws any of them in a window that many pixels wide with the same layout, which is
much faster without a graphics card.

`look` is the benchmark for how the game looks and how fast it draws. It photographs the same views
every time (each of the way's machines asleep and awake, the whole island, the ringed giant, the
first wake as its light runs) and times the frames at each while the camera turns slowly, with vsync
off so the numbers are the drawing's and not the screen's refresh rate. The frame rates go to
`look.txt` beside the shots, so two versions can be compared picture by picture and
number by number. Build with `--release` for numbers worth comparing.

```bash
GAME_SCRIPT=look GAME_SEED=7 GAME_SAVE=/tmp/fp-look.ron cargo run --release -p game
```

`lights` photographs every station's view in each of the six lights, to check that they all read as
well at night. To hold one light while you play, set `GAME_LIGHT` to its name (`night`, say); `F8`
then steps through the rest.

```bash
GAME_SCRIPT=lights GAME_SEED=7 GAME_SAVE=/tmp/fp-lights.ron cargo run -p game
```

To play by hand without the bookkeeping, `prefill` puts the tour's ruler readings in the notebook
and keeps each station's blueprint (and the calculator, at the haul track and the channel) filled
with the tour's formula. A formula appears once the readings it needs exist: the chase waits for
the crawler's stopwatch time, gravity for a cliff drop reading, the channel and the ridge for the
calibrated `g`. Walking, carrying, running experiments and committing stay yours. Type over a
blueprint and it is left alone; clear it to get the formula back.

```bash
GAME_SCRIPT=prefill GAME_SEED=7 GAME_SAVE=/tmp/fp-prefill.ron cargo run -p game
```

## Layout

| Path | What |
|---|---|
| `docs/` | game design, curriculum, tutor, architecture |
| `crates/physics_core` | units, calculator, exact simulators, puzzles, save — no engine |
| `crates/tutor` | read-only tutor: snapshot, prompt, leak filter, provider adapter — no engine |
| `game` | the Bevy application |
| `assets/curriculum` | chapter text as data |
