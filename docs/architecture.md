# Architecture

Rust workspace, three crates. The two logic crates have no engine dependency: they test in seconds, and
the tutor's isolation from the game is a property of the dependency graph.

```
crates/physics_core   units, calculator, exact simulators, puzzle model      (no Bevy)
crates/tutor          snapshot, prompt, provider adapters, leak filter       (no Bevy)
game                  Bevy application: world, avatar, stations, interface
assets/curriculum     chapter content as data (.ron)
docs                  design documents
```

`game` depends on both logic crates. `tutor` depends on `physics_core` for shared data types only.
Nothing depends on `game`.

## physics_core

| Module | Contents |
|---|---|
| `units` | `Dim` (exponents over the SI base units), `Quantity` (SI value + `Dim`), unit table, formatting |
| `expr` | calculator: parser and evaluator for expressions with units and named variables; reports dimension errors |
| `ballistics` | closed-form projectile motion: position at a time, time and place of landing, height at a distance |
| `beam` | the beam, chapter 1.1's side-machine: its seeded loads, what a release does with the blocks on its seats, and the tests that the last load can't be fiddled into |
| `materials` | the materials table (density, specific heat, conductivity, resistivity, refractive index, colour) |
| `puzzle` | chapter and puzzle definitions, seeded instance generation, evaluation of committed inputs, worked solutions |
| `circuit` | direct-current circuits solved by nodal analysis: resistances, supplies and plain connections joined at nodes |
| `first_light` | chapter 1.2: its seeded numbers (`Ch2Layout`), the circuit each machine makes as it stands, how its five puzzles are judged, their experiments and worked solutions, and what the meter reads |
| `matching` | the matching lamp, chapter 1.2's side-machine: what each stone carries, the dead socket, the lamps to match, and the tests that guessing doesn't get there |
| `demo` | the experiment at each of chapter 1.1's stations, decided in closed form like a test: strobe times, the dropped and fired blocks, the two-angle shots |
| `content` | chapter words as data: briefs, concept pages and where each is found, each page's Earth scene and quiz, experiment questions, the side-machines off the road; and the tier's words, with the light for each count of chapter 1.2's puzzles solved (`Light`, a preset the game draws) |
| `notebook` | named readings; the calculator's variables |
| `progress` | the save: seed, attempts, completed puzzles, notebook, pages found, demonstrations watched, what is placed, quiz questions answered right, each side-machine's blocks, loads held and wake |

A puzzle is a **kind** (Rust code: how to generate numbers from a seed, how to judge an attempt, how to
write the worked solution) plus **content** (data: title, brief, concept cards, number ranges). Adding a
puzzle of an existing kind is a data change; a new kind is a code change with tests.

## Two physics layers

- **Exact simulators** (`physics_core`) decide every outcome. They are closed-form or fixed-step
  integrators with tests against analytic results. The verdict never depends on frame rate.
- **The physics engine** (`avian3d`) is for illustration: debris, tumbling, bouncing, collapse.

Hand-off rule: the exact simulator moves an object until the event that is judged (a landing, a strike).
At that instant the verdict is recorded and the object becomes an engine-driven body with the velocity
it had. What the engine does afterwards cannot change the result.

A test counts from the moment it is committed: its charge is used then, and the save file holds the
whole attempt (`Game::begin_test`), so quitting while it plays cannot take it back. The game itself
shows the verdict, and counts the puzzle solved, only once the world has played it out
(`Game::finish_test`).

## game

| Module | Contents |
|---|---|
| `intro` | title menu (with 3-slot save management and quit) and the intro behind it: the placeholder sets for levels III and II, the ship, smoke and dust, the hand-over to the player's view |
| `cinematic` | the intro's timeline as plain functions: camera, ship parts, fades, captions and events at any moment of the loop (tested without the engine) |
| `state` | the shared game state: both chapters, their seeded layouts, the save and its numbered slots (read-only inspection, moved aside if it can't be read, written whole by renaming a new file over it), the test still playing out, and what the interface shows |
| `session` | world lifecycle: builds save-dependent entities on `BuildWorld` at startup and cleanly despawns and rebuilds them when switching save slots, starting a new game, or returning from the pause menu |
| `island` | the island built from the chapter layout in whole blocks: the coast, the puzzle sites kept flat, the route along the ancient way from the wreck to the skiff, the places (`Sites`) everything else reads |
| `branch` | the second branch of the road, chapter 1.2's: the pile, the bars, the harbour lamp, the break, the cradle, the stand and the matching lamp, built in blocks from `Ch2Layout`, with the runs of quartz between them |
| `graphics` | the quality setting (`[graphics] quality` in `settings.toml`, or `GAME_QUALITY`) and the camera's look: high dynamic range, TonyMcMapface tonemapping, the colour grade, bloom, anti-aliasing (MSAA on low, SMAA on high), ambient occlusion and finer shadows on high; how strongly each glowing thing is drawn (`glow`), so the order of what glows is set in one place; the blocks' material (`BlockSurface`, its shader `blocks.wesl`), which draws a fine pattern for each material inside every face |
| `water` | the sea: one plane drawn by its own shader (`water.wesl`) from a map baked from the block grid, one texel per column, of the water's depth and how near the land is (shallows and depths, foam at shores and cliffs, surf over a reef); the map is worked out again around blocks at the water's level when they change |
| `particles` | small things in motion, each a tiny cube: drops where something falls into the water, dust where a block is set down or stonework moves, spray at cliffs, motes from the awake quartz, and a wake's flourishes (the light's bright head and its trail, the burst as a machine wakes, the way's quartz brightening once); others ask for a burst with `particles::burst`; nothing drifting is made while a test, an experiment or the ruler is going |
| `aloft` | the sky's motion: clouds drifting high on the wind (no shadows), flocks circling far out over the sea (a test keeps them off the island) |
| `scenery` | everything looked at and never touched: the island's meshes, the sea bed, the sky, haze, distant islands and small plants (which lean in the wind: `Sway`, its vertex shader `sway.wesl`) |
| `sky` | the light, from afternoon to night: the sun, the sky's colours, the haze, the stars and the pools of light under the lamps, for each of the six lights (`Sky::of`); it moves while a wake of chapter 1.2 plays. `GAME_LIGHT=night` (or another light's name) holds one, and `F8` then steps through all six |
| `props` | the shapes of what tests move and of the wreck's loose debris, each inside the box the simulation reasons with |
| `voxel` | fixed-size block grid, island generator driven by the chapter layout, face-culling mesher (each vertex carries its block's material in its first UVs, for the blocks' shader), ray cast; glowing blocks that are dark for now (the way's sleeping quartz) |
| `player` | avatar, kinematic movement against the block grid, orbit camera |
| `avatar` | the avatar's jointed body and its animation: idle, walk and run, jump and land, working a console, watching a test, reacting to the result, looking where Vernier looks |
| `stations` | the builders' consoles and lamps (their quartz lit as each machine wakes), proximity and interaction, the active puzzle, and the camera's view of its puzzle while a station is open |
| `sim` | experiment and test playback, hand-off to the physics engine (whose view of the island is built again when the way's blocks come or go), handbook pages written by what is seen |
| `rig` | launchers that show the blueprint: the tilting arm and the speed gauges |
| `ruler` | two-point measurement tool |
| `meter` | the volt and ampere meter: two contacts for a voltage, one conductor for a current; it reads the circuit as it stands, and only one of the ruler and the meter is out at a time |
| `carry` | carrying: pick up, the ghost of where it goes, put down; the slots stations read (the rail cart's block and the ledge launcher's jack frame, which raises it), quarry drop-stones released off the sea-cliff ledges, and the beam's seats |
| `fittings` | what chapter 1.2's machines are fitted with by hand (the cable, the pack, dark stone, copper bars, fuses, banded stones): where each is, what `F` would do with it, and doing it |
| `circuitry` | chapter 1.2's machines at work: the motes of current round each loop, the lamps' brightness, the sliding contacts and the fittings, drawn from the circuit's solution |
| `match_lamp` | the matching lamp off the road: its console and panel, closing its path, a stud lit for each lamp matched, and its wake |
| `beam` | the beam off the road: its console and panel, the beam and its blocks as entities that turn together on a release, a stud lit for each load held, and its wake (its quartz and lamp, then the path to the road, lit while the player watches, with no letterbox) |
| `ui` | panels: station (brief, instruments, blueprint, result), notebook and calculator, the handbook's frame, chat |
| `handbook` | the handbook's pages: words with formulas boxed, each page's looping Earth picture (motion in closed form by `tracks`, tested without the engine), the optional quiz |
| `pictures` | chapter 1.2's Earth pictures, which `handbook` plays as it does chapter 1.1's |
| `vessel` | the builders' skiff on its slipway, which takes its helm once the north gate wakes, and the sight the crawler carries (where it is, `waking` says) |
| `waking` | the ancient way's machines asleep and awake: everything follows from the stage (how many puzzles are solved, counted for each chapter on its own: `Stages`). Each machine's quartz has a wake set (lit when the light reaches it) and a done set (lit when its own job is done); its stonework rises or sinks step by step (layer by layer for the ramp, the stone gate's leaf and the seal in the pass through the spine; the bridge over the channel rises pylons first, then its deck out from both banks, with its cables, which are meshes); each machine's console and lamps light as it wakes (`stations` draws them). The wake that plays after a pass (a pure timeline: the job's quartz lighting, the crane lifting the sight off after the crawler's pass, the bridge rising after the casket's, the light running up the road, the machine waking and its console lighting, the camera gliding home), its camera (its view is picked by playing the wake ahead, so that as little as possible comes between the camera and what it follows) and its letterbox; the quartz on the machines' moving parts |
| `tutor_bridge` | builds the snapshot, starts a request, polls for streamed text |
| `companion` | Vernier's on-screen eye: the landmarks it can look at, the director that picks where it looks and what it says, drawing the eye, beam and speech |
| `devscript` | scripted run for automated screenshots (development only); `way` photographs each machine asleep, waking and awake; `look` photographs fixed views and times their frames, the benchmark for the look; `light` plays chapter 1.2; `lights` photographs every station in each of the six lights |
| `prefill` | `GAME_SCRIPT=prefill` (development only): notes the tour's ruler readings and keeps each blueprint filled with the tour's formula, while the player plays by hand |

The island is generated from the same seeded layout that the puzzles read, so a distance measured in
the world and the number the simulator uses are the same number.

The island is built awake, with the way's quartz lit and the ramp onto the outcrop standing, and
every island test checks that world. `waking::settle` puts it to the save's stage in `main`, before
anything is meshed or collides; a test checks that sleeping and waking stage by stage gives back the
island as built, that the ledge is out of reach until the ramp rises, that the north island is
out of reach until the bridge stands (the channel runs from coast to coast, and the avatar can't cross
water too deep to wade, `island::too_deep`: it falls in and comes back where it stepped off), that the skiff is out of reach until the seal sinks after the last
puzzle (the spine runs from coast to coast, a reef under the water at both ends, and nothing climbs
it), and that neither launcher's line is touched by the way at any stage.
When the way's blocks change for good (as a wake ends, or on a new game), `sim` builds the physics
engine's static collider again, so tumbling debris meets the island the avatar walks on.

The block grid is not quite fixed: movable blocks are blocks of the world too, so they can be stood on and
measured. When one is picked up or put down, `carry` lists the changed cells and `scenery` meshes
those chunks again. A puzzle input can be **placed** rather than typed (`InputSource::Placed`): the
blueprint then reads it from the world (the blocks in the jack frame), and the save keeps it.

## Building placed puzzles

What a station reads from the world is a `carry::Slot`: `Cart` (one block) and `Frame` (a stack of
blocks). Each holds one number, which is the save's `placed` value for its puzzle. Quarry
drop-stones are carried (`Item::QuarryStone`) and released directly off either drop lip with `F`
(`Request::DropStone`), without a console slot. Adding a placement is adding a slot:

- `carry::target_for` says what `F` would do from where the avatar stands and faces; it is pure and
  tested without the engine. `carry::apply` does it, and is also what the scripted tour calls.
  `carry::set_slot` makes the world show what a slot holds (blocks, the launcher's height, a pin)
  and lists the changed cells for re-meshing.
- `physics_core` says what a placement means: `Instance::built` puts it in words (station panel,
  tutor) and `Instance::unready` refuses a test until something is in place. `sim::judge_commit`
  runs that check before anything typed is read, so such a refusal writes no handbook page.
- Things that move with what is placed follow `Sites` changing: `ruler::follow_pins` (pins by index,
  such as `Sites::channel_release_pin`; a pin at `Pin::AWAY` is not in the world),
  `sim::follow_launcher`, `rig::ride_the_stack`. Vernier's director (`companion::choose_gaze`) is pure
  and tested; its `Facts` say what is carried and whether the puzzle's slot is empty.

Rules learned the hard way:

1. **Measure how fast a guess finds the answer.** Every placed answer gets a guesser test in
   `puzzle.rs` (`tests_by_guessing`); see "What makes guessing a bad strategy" in the game design.
2. **Old saves keep their numbers.** New layout numbers are drawn after the ones already drawn at the
   end of `Ch1Layout::generate`; draws no longer used stay in place, discarded. Extend
   `older_saves_keep_every_number_but_the_channels` with any number you touch.
3. **Leave room for the player's own measurement.** Later puzzles use the player's `g`, good to about
   0.5 %. Nothing that decides pass or fail may sit closer than that to an edge (`BAND_MARGIN`, 1.5 %,
   is the ledge launcher's).
4. **Stay on the flat ground the island keeps.** Shots and placements stay inside the `Plan` zones in
   `island.rs`; island tests compare the terrain along each launch line with the simulator's profile.
5. **Hide placed answers from Vernier without over-redacting.** A small whole number is too common to
   redact everywhere: scope each secret by the unit words that follow it (`tutor/src/context.rs`, the
   ridge and the channel), and put numbers in plain view (plates) in `known_numbers`.
6. **Stations freeze the avatar.** Carrying happens with the panel closed, and a commit reads what is
   placed at that moment. Walking away from a console closes its panel.
7. **Movable blocks are blocks, not entities.** One is `Material::Limestone` in the voxel world plus
   a `BlockMark`, put in after `sim::setup` so the physics engine's static collider never contains it.
   Something that is not a whole block (a quarry drop-stone, the block riding the cart) is an entity.

## Two chapters at once

Chapters 1.1 and 1.2 are open from the start and stand on one island. Stations are numbered straight
through, 1.1's five and then 1.2's five (`state::PER_CHAPTER`, `state::FIRST_LIGHT`), and what follows
from progress is counted for each chapter on its own:

- `state::Stages` holds a stage for each chapter. A pass wakes the next machine of its own chapter, and
  the skiff takes its helm from 1.1's last stage and its power from 1.2's.
- The light follows the number of 1.2's puzzles solved, and nothing else (`Game::light_at`).
- Chapter 1.2's numbers are drawn from a stream of their own (`Ch2Layout::generate`), so a save made
  before the chapter existed keeps every number of 1.1.

What is built by hand in 1.2 is not blocks, so it is not a `carry::Slot`. `fittings` keeps it, and
`first_light` turns it into a circuit that `circuit` solves. The verdict, the meter and the drawing
(`circuitry`) all read that one solution, so a wrong wiring does in the world what it does in the test.

## Building side-machines

A side-machine (see the game design) is not a puzzle: it has no index among the stations, no stage of
the way and no charges, so nothing that counts puzzles sees it.

- Its words are a `SideDef` in the chapter's `sides`, and its page is found by `Found::Side(id)`.
  `Chapter::problems` checks that each writes a page, that no puzzle needs that page, and that its
  spoken lines hold no digits; remarks may name it in `Before` and `After`.
- The save keeps it in `Save::sides`: what is built on it, how many of its cases have held, whether
  it has woken. `Save::is_found` counts a woken one's page as found.
- Its logic lives in its own `physics_core` module (`beam`), with a test that the last case can't
  be reached from the one before by one move, and that few of everything the pile allows solve it.
- The matching lamp follows the same rules: `matching` in `physics_core`, `match_lamp` in the game, and its
  stones in `fittings`.
- In the game the beam is one module (`beam`): its place in `Sites` (built by `island`, with a zone of
  flat ground and a path of quartz to the road, which `beam::settle` darkens in `main` until it wakes),
  its console (`Ui::beam_open` and `Ui::near_beam`; `Ui::at_console` covers stations and it alike,
  for what freezes the avatar or quiets Vernier), and its own pieces of `carry` (a `Yard`, and targets
  of its own instead of a `Slot`). Vernier's director watches its releases and its wake; the tutor's
  snapshot names it, and whether it is awake, and nothing more.

The game starts in `Mode::Menu` (title menu, intro playing). The avatar, camera, stations, panels and
Vernier only run in `Mode::Playing`, which Start switches to once the camera has glided to the player's
view. Everything the intro made is despawned then, except the mainland, which stays as the far shore of
the strait.

## tutor

See `tutor.md`. The network request runs on its own thread and reports through a channel that the game
polls once per frame; the game never blocks on the network.

## Interface

Panels use `bevy_egui` (text entry, scrolling, simple plots drawn directly).

## Testing

CI (`.github/workflows/ci.yml`) runs `cargo fmt --check`, `cargo clippy` with warnings denied, and
`cargo test` for the whole workspace, on the toolchain `rust-toolchain.toml` pins.

- `cargo test -p physics_core` — units, calculator, simulators against closed-form results, every puzzle
  solvable across 1,000 seeds, a 10 % wrong answer fails.
- `cargo test -p tutor` — snapshot, prompt, leak filter, adapter against a local stand-in server.
- `cargo test -p game` — the island against the simulators' assumptions, the intro's timeline (pieces
  land at their wrecks, nothing flies through the ground, no visible jumps, the hand-over ends on the
  player's view).
- `GAME_SCRIPT=<name> cargo run -p game` — scripted run (`tour`, `walk`, `intro`, `pose`, `way`, `beam`, `look`, `light`, `lights`) that drives
  the game and writes screenshots. The tour loads the rail cart, times the crawler and catches it,
  drops quarry stones from both quarry ledges to time them, and carries the ledge's blocks into the jack frame. Headless, it runs under
  `xvfb-run -a -s "-screen 0 1920x1080x24"` (with `libxkbcommon-x11-0` and `mesa-vulkan-drivers`
  installed) and takes about ten minutes. `GAME_WINDOW=960` draws a smaller window with the
  same layout, which is much faster without a graphics card.
- `GAME_SCRIPT=prefill GAME_SAVE=/tmp/fp-prefill.ron cargo run -p game` — not a script: the player plays by hand while the
  tour's ruler readings are noted and its formulas are kept in the blueprints (`game/src/prefill.rs`).
  Without `GAME_SAVE` it writes into the real save, `saves/slot1.ron`.
