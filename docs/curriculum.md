# Curriculum

Ordered by difficulty, not by domain. Three tiers; each tier visits mechanics (M), electromagnetism (E),
thermodynamics (T) and optics (O) at a deeper level. A chapter unlocks when its prerequisites are complete.

Each chapter has 4 to 6 puzzles and ends in a capstone that installs a ship part. Only tier 1,
chapter 1 is built in the slice; its tutorial and four puzzles are specified at the end of this document,
followed by the design of chapter 1.2, which is the next to build.

A chapter's words (Vernier's lines, the handbook pages, the briefs) follow [writing.md](writing.md),
and `cargo test` checks every chapter file against the rules it can check.

Reading the tables: **Maths** is the hardest mathematics the chapter needs. **Needs** lists
prerequisite chapters.

## Tier 1 — Skiff (secondary school; algebra)

The builders' skiff crosses the strait to the main hull, where the rest of Vernier is. It lies asleep on
its slipway; each chapter wakes the part the crossing needs (see "The story" in the game design).

| # | Chapter | Concepts | Maths | Needs | Ship part | Example puzzles |
|---|---|---|---|---|---|---|
| 1.1 | M — The Helm | position, velocity, relative velocity, acceleration; free fall; projectile motion | quadratics, basic trigonometry | — | skiff's helm | time a crawler and catch it on a marker; measure local gravity from a timed drop; launch a casket across a channel to the next island; clear a ridge and land in the circle |
| 1.2 | E — First Light | charge, current, voltage, resistance; Ohm's law; series and parallel; electrical power; internal resistance | linear equations | — (opens beside 1.1, after its tutorial) | skiff's lamps and power loop | size a resistor so a lamp runs at its rating; voltage drop along a long cable; what worn cells can deliver; three lamps, one supply: series or parallel?; choose a fuse |
| 1.3 | M — The Haul | Newton's three laws; weight; normal force; static and kinetic friction; inclines | vectors in components | 1.1 | haul winch, hull stones up the slipway | mass of a block stack from density; friction coefficient from the tilt angle at which a sled slips; winch tension up a ramp; pull needed to cover a distance in a set time |
| 1.4 | T — The Forge | temperature; heat; specific heat; mixing; latent heat | linear equations | 1.2 | hull stones refired | energy to bring a stone to firing temperature in the builders' kiln; final temperature of a quench bath; energy to melt a charge; heating time with an electric element |
| 1.5 | M — The Lift | work; kinetic and potential energy; conservation; power; efficiency | quadratics | 1.3 | skiff drive | counterweight for an elevator; spring compression for a launch speed; motor power to raise a load in a set time; braking distance |
| 1.6 | O — The Beacon | straight-line light and shadows; law of reflection and plane mirrors; refraction and Snell's law; refractive index; total internal reflection and critical angle | basic trigonometry | 1.1, 1.2 | skiff's beacon | align plane mirrors around rock outcrops to bounce a beam onto a receiver; measure the refractive index of an unmarked builders' crystal from a bent ray; aim a beam into the cove so it refracts onto a submerged reef marker; set the entry angle of a quartz light guide for total internal reflection |
| 1.7 | Test flight — Skiff Trial | all of tier 1 together | — | 1.1–1.6 | skiff awake | thrust for the required acceleration at the built mass; battery energy for the crossing; motor temperature must stay under its limit; beacon beam steered past the strait's reefs |

## Tier 2 — Orbiter (upper secondary to early university; vectors, trigonometry, logarithms, first calculus)

| # | Chapter | Concepts | Maths | Needs | Ship part | Example puzzles |
|---|---|---|---|---|---|---|
| 2.1 | M — The Gantry | torque; equilibrium; centre of mass; tension at angles | vector components | 1.7 | orbiter hull frame | counterweight a crane arm; centre of mass of a block assembly; cable tensions; landing legs that do not tip |
| 2.2 | M — Staging | momentum; impulse; collisions; thrust; rocket equation | logarithms | 2.1 | thruster stack | recoil of a cart; docking speed after an inelastic join; thrust from mass flow; propellant for a required change in velocity; two stages against one |
| 2.3 | E — The Capacitor Bank | Coulomb's law; electric field; potential; capacitance; stored energy | inverse-square laws | 1.7 | ignition system | levitate a charged dust grain; deflect a particle between plates (reuses 1.1); capacitors in series and parallel; energy for one ignition pulse |
| 2.4 | T — Pressure Hull | pressure; ideal gas law; internal energy; first law; isothermal and adiabatic processes | exponents, area under a curve | 1.7 | life support tanks, compressor | tank pressure at noon temperature against its limit; amount of air for the cabin; work to compress; read a pressure–volume diagram |
| 2.5 | O — The Star Tracker | spherical mirrors; thin lenses and the thin-lens equation; lensmaker's equation; real and virtual images; magnification; compound optical instruments; chromatic dispersion in prisms | reciprocals, small-angle trigonometry | 1.7 | star tracker, solar concentrator | curve a concave reflector to focus sunlight onto a collector; place a quartz lens to cast a sharp horizon image on a sensor; pick two lenses and their spacing for a star-tracker telescope; separate two spectral lines onto twin detectors through a prism |
| 2.6 | M — Reaction Wheels | angular kinematics; moment of inertia; angular momentum; rolling | sums over blocks | 2.1 | attitude control | spin-up time under a known torque; moment of inertia of a block wheel; turn the hull by spinning a wheel the other way |
| 2.7 | E — The Generator | magnetic force on charges and currents; flux; Faraday and Lenz; motors, generators, transformers | rates of change | 2.3, 2.6 | power plant | force on a current-carrying rail; radius of a particle's path in a field (isotope separator); voltage from a rotating coil; transformer turns ratio |
| 2.8 | T — Heat Shield | conduction; thermal resistance; convection; radiation; Newton's law of cooling | exponentials | 2.4 | heat shield, radiators | heat flow through a layered wall (same mathematics as 1.2); radiator area to reject a load; cooling time; insulation thickness |
| 2.9 | M — Orbit | simple harmonic motion; pendulum; circular motion; gravitation; circular orbits | square roots, proportionality | 2.2 | dampers, flight computer I | period of a mass on a spring; re-measure gravity with a pendulum; orbital speed and period at a chosen height; a relay that stays overhead |
| 2.10 | Test flight — Orbital Insertion | all of tier 2 together | — | 2.1–2.9 | orbiter complete | velocity budget across stages; power budget in sunlight and shadow; thermal balance in orbit; star tracker focus and field of view for attitude lock |

## Tier 3 — Starship (first-year university; calculus, differential equations)

| # | Chapter | Concepts | Maths | Needs | Ship part | Example puzzles |
|---|---|---|---|---|---|---|
| 3.1 | M — Spin Gravity | work by a varying force; moment of inertia by integration; rigid-body dynamics | integration | 2.10 | habitat ring | work along a path with a varying force; inertia of a continuous ring and spokes; spin rate and radius for comfortable weight |
| 3.2 | E — The Magnetic Nozzle | Gauss's law; Ampère's law; fields of symmetric sources; solenoids | flux and line integrals | 2.10 | ion engine | field of a charged plate, wire and shell; solenoid current for a required field; confine a beam |
| 3.3 | M — Resonance | damped and driven oscillation; resonance; travelling and standing waves; Doppler shift | second-order differential equations | 3.1 | hull tuning, ranging sonar | choose damping to settle in time; move a natural frequency away from the engine's; standing waves in a fuel line; closing speed from a shifted echo |
| 3.4 | E — The Tuner | RC and RL transients; LC oscillation; impedance; RLC resonance; power factor | first-order differential equations, complex numbers | 3.2, 3.3 | radio | time constant for a delay; tune to a carrier frequency; match a load |
| 3.5 | T — The Reactor Cycle | second law; entropy; Carnot limit; engine and refrigeration cycles | integration, logarithms | 2.10 | main power cycle, cryogenic plant | best possible efficiency between two temperatures; net work of a cycle; entropy change of mixing; refrigeration for stored propellant |
| 3.6 | M — Transfer Window | orbital energy; elliptical orbits; Kepler's laws; transfers; escape | conservation laws with calculus | 3.1 | navigation computer | speed at any point of an ellipse; a two-burn transfer; escape speed; when to leave |
| 3.7 | E — The Antenna | displacement current; Maxwell's equations; electromagnetic waves; intensity; radiation pressure | wave equation | 3.4 | deep-space communication, light sail | wave speed from the two field constants; antenna length for a frequency; received power at a distance; force of sunlight on a sail |
| 3.8 | T — Fuel Lines | kinetic theory; speed distribution; mean free path; continuity; Bernoulli; viscous flow | statistics, integration | 3.5 | propellant feed | molecular speeds at tank temperature; flow speed through a narrowing; pressure drop along a line |
| 3.9 | O — The Interferometer | double-slit interference and path difference; thin-film interference; single-slit diffraction; diffraction gratings; Rayleigh criterion and resolving power; polarization (Malus's law, Brewster's angle) | trigonometry, small-angle approximations, wave superposition | 3.7 | spectrometer, deep-space imager | size an anti-reflective quartz coating so reflected waves cancel at a target wavelength; choose a grating spacing to split a star's spectral lines; size the main mirror aperture to resolve a distant beacon; set polarizers and Brewster's angle to cut window glare without losing the signal |
| 3.10 | Finale — Departure | everything | — | 3.1–3.9 | starship complete | mass, velocity, power, heat, optical navigation and communication budgets must all close |

## Cross-links worth keeping

These are deliberate reuses, flagged so that later chapter design does not lose them.

- 1.1 kinematics returns in 2.3 (a charged particle between plates is a projectile).
- 1.2 series and parallel returns in 2.3 (capacitors), 2.5 (thin-lens reciprocals) and 2.8 (thermal resistance).
- 1.5 energy returns in 2.9 (orbital energy) and 3.6.
- 1.6 Snell's law and refractive index return in 2.5 (lenses and dispersion) and 3.9 (thin-film phase shifts and Brewster's angle).
- 2.9 simple harmonic motion returns in 3.3 (mechanical) and 3.4 (electrical): one equation, two worlds.
- 2.4 first law returns in 3.5.
- 3.3 wave superposition and 3.7 electromagnetic waves unite in 3.9 (interference, diffraction and polarization).

## A possible tier 4

Special relativity, an introduction to quantum physics, and statistical mechanics fit the same pattern
(a fourth ship stage, all domains advancing together). Not designed here.

---

## Slice specification: 1.1 The Helm

Planet gravity `g` is drawn per save from 6.5 to 13.5 m/s², excluding 9.3 to 10.3 so that the familiar
value never works. All lengths are whole metres so they can be checked by counting blocks.

The stations are the machines of the ancient way (see the game design's story): asleep at the start,
woken one by one as each job is done right. Each has its own console, which wakes with it. The
builders give no numbers; every orange mark is the castaway's. Each puzzle's **Wakes** line says what its pass wakes (see `game/src/waking.rs`).

### Puzzle 0 — The supply rail (tutorial)

- **Story.** The builders' cart, and the one console on the island that still glows; nothing hard,
  this is how every station works. Pass: the marker lit when the cart stopped on it, and Vernier did nothing.
- **Wakes.** The marker's quartz, then the stone gate at the end of the stretch, which opens; the cart
  goes on through as the haul cart.
- **Purpose.** Teach the station loop before any physics: brief, ruler, notebook, blueprint, units,
  commit, result, charges. It needs no mathematics; the answer is the measurement itself.
- **Brief.** The builders' cart, on a straight, level rail sunk into the road beside the wreck,
  drives exactly as far as it is told and stops. Load it, then send it to the orange marker.
- **Carrying.** The cart starts empty and will not run so. A block of the builders' stone lies
  beside the rail start; the player picks it up (`F`) and puts it on the cart (`F`), which teaches the verb the
  channel needs, with nothing at stake. Committing with an empty cart is refused for free ("load the
  cart first"), before anything typed is read, so it is not the first commit that writes the page.
  The block rides with the cart on every run and stays on it; it can be taken off again and put
  back down beside the rail, and the save keeps whether it is loaded.
- **Investigate.** Ruler: the cart's starting point to the marker centre (both pinned, on the near
  side of the rail so the cart does not hide them). The distance is a whole number of metres, 9 to 17,
  drawn after every other number so existing saves keep their layout.
- **Predict.** Enter the run distance: the notebook name (`d1`) or the number with its unit. A bare
  number is refused with the reason and costs no charge, which is the lesson about units.
- **Pass.** The cart stops on the marker (one block, so centre ± 0.5 m). Too short or too far is
  reported in metres. The rail is 24 m long; longer runs are refused.
- **Gates.** Puzzle 1 requires it, and so will the first puzzle of 1.2. (Puzzle ids are `1.1.0` to `1.1.4` in this order; saves made before
  the haul track was added used other ids and are not read.)
- **First page.** The first value committed here with the cart loaded, tested or refused, writes
  *Measurements carry units*: the handbook is met in the tutorial.

### Puzzle 1 — Catch the crawler

- **Story.** The crawler is the builders' own, still walking its rounds, and it carries the sight on
  its back: the piece the launchers aim with. Pass: the sight is on the crane, and the launchers can
  aim once they know how hard the planet pulls.
- **Wakes.** The transfer crane's arm, which lifts the sight off; then the light runs to the sea-cliff quarry.
- **Purpose.** Velocity and relative velocity, before any acceleration: textbooks start here, and the
  sea-cliff quarry's strobe ("evenly, or further apart?") then has a steady motion to be compared with.
- **Brief.** The builders' crawler walks the haul track round after round; from its mark at the end
  of a round it sets off at one steady speed, and cannot be stopped. The haul track is the rail's
  stretch past the stone gate, and the haul cart is the tutorial's cart, gone on up the line: it
  stands behind the crawler on the same track and runs at whatever speed is set. When the cart reaches the crawler the two couple; the load
  can only be lifted off at the transfer marker. Set the cart's speed so it reaches the crawler there.
- **Investigate.** Ruler: the cart's front coupler to the crawler's rear coupler (the head start
  `D`), the cart's front coupler to the transfer marker's centre (`M`), and timing post A to timing
  post B (`s`). Pins for the couplers and the marker sit on the near side of the track; the posts'
  pins are on top of them. All are whole metres. Stopwatch: every run of the experiment times the
  crawler from post A to post B and notes it (`t1`, ...), to 0.01 s. The crawler's speed is written
  nowhere; it is worked out from `s / t`.
- **Try it first.** "The crawler and the haul cart leave their marks together, the cart at a lower
  steady speed. A flash marks both at equal moments. How does the gap between them change?" Grows by
  the same amount every moment / grows faster and faster / stays the same. The cart runs at half the
  crawler's speed, away from the answer. Both leave evenly spaced afterimages. Writes *Velocity* and
  *Relative velocity*.
- **Predict.** Enter the cart's speed. The cart is rated to 8 m/s (on the station); faster, or zero,
  is refused for free.
- **Test.** Both set off from their marks together and keep their speeds. The cart reaches the crawler
  at `t = D / (v − u)`, `x = v D / (v − u)`; the crawler stops at the buffer at 40 m.
- **Pass.** The cart reaches the crawler on the marker (one block, so centre ± 0.5 m). A miss says
  where, in metres before or past the marker centre, or that the crawler reached the buffer still
  ahead of the cart. The result panel draws both runs as distance against time: two straight lines
  that cross where the cart reached the crawler.
- **Relations.** `u = s / t`; the gap closes at `v − u`; `v = u M / (M − D)`.
- **Design of the numbers.** The crawler runs at 1.2 to 2.4 m/s, the posts are 10 to 14 m apart (so
  the stopwatch reads 4 s or more, good to about 0.12 %), the head start is 5 to 10 m and the marker
  22 to 32 m out. Draws are kept only where the speeds that pass reach at least 0.6 % either side of
  the one needed, five times the stopwatch's error, so the player's own `u` always does. These numbers
  are drawn after all the others, so the rest of the island stays as it was for a seed.
- **Guessing.** A guesser who halves the cart's range on the side each miss points to needs 6.4 tests
  on average and is done within three in 6 % of saves. A test in `puzzle.rs` keeps it so.
- **Gates.** Puzzle 2 requires it.

### Puzzle 2 — Local gravity

- **Story.** The launchers do exactly what they are told and work nothing out, and Vernier's backup only
  knows home's gravity: Vernier would rather have the player's number than its guess. Pass: the
  player's g is in Vernier, and every later shot is worked out with it.
- **Wakes.** The counterweight plunges cleanly through the stone water shutter into the cove, a vein
  of quartz lights up the cliff face to the outcrop, the ramp onto the outcrop surfaces, and the
  sight is set on the ledge launcher.
- **Brief.** The launchers need this planet's gravitational acceleration.
- **Investigate.** Pick up a quarry drop-stone (`F`) from the stack beside the console, walk to either
  orange drop lip (the 1 m low quarry step right beside the console or the deep sea-cliff rim, 9.4 to
  11.4 m straight above the cove water), and press `F` to release it straight down from rest (free,
  repeatable). Vernier's stopwatch times release to impact (or splash) and logs `t` only into the
  notebook; measure the drop height `h` yourself with the ruler (`R`). The cove below is deep water,
  so jumping off splashes the castaway cleanly back onto dry ground.
- **Short drops are worth less.** Readings are rounded to 0.01 s, so at the 1 m low step (about 0.38
  to 0.55 s) the rounding alone is up to about 2.6 % of `g`, rough enough to push high-g worlds past
  the 2 % pass. The deep cliff rim (9.4 to 11.4 m straight into the cove water, always over a second)
  gives `g` to within 1 %.
- **Try it first.** "How will flashes at equal moments be spaced?" Evenly / further apart lower down /
  closer together. A quarry stone falls down the dark slate-violet cliff face into the sea with amber
  afterimages and ticks whose gaps grow. Writes the pages *Acceleration* and *Free fall*.
- **Predict.** Enter `g`.
- **Test.** A heavy builders' counterweight hangs from a stone davit overhanging the sheer,
  unclimbable outcrop spur (`14.4` to `16.4 m` above the cove water). Two sliding pale-stone shutter
  leaves set in a waterline collar frame the water directly beneath it. When `g` is committed, the
  counterweight releases and the shutters slide open at the predicted arrival time
  `t_pred = sqrt(2 H / g)`. Within 2 %, the counterweight plunges cleanly through the open shutter
  into the cove; outside 2 %, it visibly strikes the closed stone shutter (before it opens if `g` is
  too low, or after it snaps shut if `g` is too high).
- **Pass.** Within 2 % of the true value. The player's `g` is then written to the notebook and used by
  the later puzzles — their own measurement, not the game's number.
- **Relation.** `h = ½ g t²`.

### Puzzle 3 — Across the channel

- **Story.** The skiff's helm, a stone tiller in the builders' own casket, waits on the ledge
  launcher, as if the way was sending it when it fell asleep. It crosses the channel to the north island: the first real
  shot with the player's g. The platform is beside the tilting launcher. Pass: the casket stays on
  the platform and the tiller waits on the tilting launcher.
- **Wakes.** Both banks; the builders' suspension bridge rises out of the water across the channel
  (its pylons first, then its deck from both banks), so the castaway can follow the helm over to
  the tilting launcher.
- **Brief.** Land the helm's casket on the strip across the channel. The ledge launcher fires
  horizontally, but its worn dial turns only within a band (`vmin` to `vmax`, found and painted on
  the rating plate by the castaway), and from the bare ledge no speed in the band reaches the strip.
  The launcher rides in a stone jack frame at the ledge's edge; every one of the builders' dressed blocks
  slid into its sockets raises it one metre.
- **Investigate.** Ruler: horizontal distance from the release point to the strip's centre, and the
  drop to it (the release point's pin rises with the launcher). The rating plate on the station gives
  the band, with a button to note it (`vmin`, `vmax`).
- **Try it first.** "One block dropped, one fired sideways, at the same moment: which reaches the
  water first?" Both at once. The test blocks leave from wherever the launcher stands. The fired
  block is slow enough to come down mid-channel; both fall the launcher's height plus the drop to the
  water (`WATER_DROP`, 11.4 m below the far bank), not
  the drop to the strip, so the time is not the puzzle's. Writes *Horizontal and vertical motion are
  independent*.
- **Build, then compute.** Work out which release heights the band allows, carry blocks (`F`) from
  the pile of eight on the ledge into the frame, then type the speed for the height built. The
  blueprint shows the frame's blocks beside the typed speed, and the save keeps them. A speed outside
  the band is refused before launch and costs nothing, so a wrong stack shows up for free once the
  speed for it has been worked out.
- **Pass.** The casket lands on the strip (one block long, so centre ± 0.5 m).
- **Relations.** `v = d / sqrt(2H/g)` for a release height `H`; the band allows
  `g d² / (2 vmax²) ≤ H ≤ g d² / (2 vmin²)`; blocks = `H −` the ledge's height, in whole metres.
- **Design of the numbers.** The ledge is 3 to 5 m above the strip and the strip 22 to 42 m out. The
  band is placed halfway between the speeds that neighbouring stacks need, so that one or two stacks
  between 1 and 6 blocks are inside it, and no stack's speed is within 1.5 % of either end: a
  player's own `g` (good to about 0.5 %) never tips a stack in or out. Both ends are rounded to
  0.1 m/s on the plate. The longest shot the dial allows, from a full frame, still comes down on the
  flat ground beyond the channel. These numbers are drawn after all the others, so the rest of an older
  save's island stays as it was.
- **Guessing.** A player who guesses but uses every miss well (halving the band on the side the miss
  points to, and moving a block when it runs out) needs 7.6 tests on average and is done within three
  in about a third of saves. The old typed-speed version took 3.9 (a third within three); the first stacking
  version, with a fixed speed, 2.8 (three quarters within three). A test in `puzzle.rs` keeps it so.

### Puzzle 4 — Over the ridge (capstone)

- **Story.** The one that matters: the tiller, come across the channel, over the ridge to the skiff on
  the builders' old quay on the north shore.
- **Wakes.** The landing circle; the seal in the pass through the spine, the ridge's wall from coast
  to coast, sinks, and the quay and the skiff can be reached; then the north gate, whose light points
  across the strait at the main hull. In the closing, Vernier hears the core for the first time: faint, but there.
- **Brief.** Launch the tiller over the ridge into the landing circle on the quay. The launcher has a maximum
  speed.
- **Investigate.** Ruler: distance to the circle, distance to the ridge, height of the ridge.
- **Try it first.** "Two slugs at the same speed, 30 and 60 degrees: which lands further away?" The
  same place, at 0.6 of the distance to the ridge, well short of it. Writes *Splitting a launch into
  components* and *Range on level ground*.
- **Predict.** Enter the launch angle and the launch speed.
- **Pass.** The tiller passes over the ridge without touching it and lands in the circle (5 m long, so
  centre ± 2.5 m). The tracked point is the tiller's underside; the brief tells the player to leave margin.
- **Design of the numbers.** The ridge is placed so that 45° does not clear it, and the speed limit
  rules out very steep shots, leaving a window of roughly ten degrees. The player must reason about
  both constraints before computing the speed.
- **Relations.** `x = v cosθ · t`, `y = v sinθ · t − ½ g t²`; on level ground `R = v² sin 2θ / g`.
- **Reward.** Once the north gate has woken, the skiff takes its helm: the tiller settles into the
  socket at its stern and the helm's quartz lights. The rest of the skiff stays dark.

### Handbook pages: Earth pictures and quizzes

Each page of the chapter shows a looping picture of its idea set on Earth, never on the island, and
has an optional quiz (two or three multiple-choice questions; Earth's numbers only). A right answer
explains itself; every question right ticks the page. Nothing in the world depends on it.

| Page | Picture | Quiz |
|---|---|---|
| *Measurements carry units* | a tape measure along a sofa: "2" against "2 m" | which value is a time; a bare number refused; km to m |
| *Velocity* | a cyclist past distance posts, strobed each second: equal steps | distance over time; evenly spaced photos; `x = x0 + v t` |
| *Relative velocity* | a car catching a bus, with the gap at each second shrinking by equal steps | same way: the difference; towards: the sum; time to close a gap |
| *Acceleration* | a car pulling away from traffic lights, strobed each second: the gaps grow, and its speed at each second rises by equal steps | speed readings to `a`; change in `v` over time; `x = ½ a t²` from rest |
| *Free fall* | an apple from a balcony, strobed (gaps grow); a feather and a hammer in a tube with no air | strobe spacing; mass does not matter; `h` after 2 s with Earth's g |
| *Horizontal and vertical motion are independent* | a marble rolled off a table and one dropped, level at every flash (shown slowed) | which lands first; horizontal speed in flight; `x = vx t` |
| *Splitting a launch into components* | a football kick with its `vx`, `vy` and `v` arrows; `vy` shrinks and turns, `vx` stays | steeper means more `vy`; `vx` at 90°; `vy` at 30° |
| *Range on level ground* | two kicks at 30° and 60° landing on one flag | the best angle; the partner angle; which stays up longer |

### Side-machine: the beam

The first side-machine (see "Side-machines" in the game design). It is off the road north of the
railway, between the wreck and the sea-cliff quarry, and can be used from the start. Its id is `1.1.s1`.

- **The machine.** A long beam of the builders' stone on a pivot post, running east and west at
  about waist height, with a shallow seat every metre from the pivot: five on each arm. The machine
  sets its own load, a stack of its plain blocks (the same blocks the player carries, without the
  orange handles), on one seat of the west arm, the load arm. A pile of seven blocks with handles lies
  about a dozen metres away, and the beam's console and lamp stand on the south side of the pivot.
- **The job.** Make the beam hold level. The player carries blocks from the pile onto any seat of
  either arm, up to three on a seat, then releases the beam at the console. Until it is released, the
  beam is pinned level, so what is built doesn't move while it is built.
- **Release.** Free, and as often as the player likes. The beam swings until one end rests on its
  stop, or holds level for a moment. The result is one line: "The beam held level.", "The load's end
  went down." or "The far end went down." It never says by how much.
- **Three cases.** When the beam holds, a stud of quartz on the pivot post lights for that case and
  the machine sets the next load. The player's blocks stay where they are.
  1. One load block on seat 2 or 3.
  2. Two load blocks on seat 2 or 3.
  3. Three load blocks on seat 5, or four on seat 4 or 5, always at least eleven more than case 2
     counted as blocks times seats.
  Cases 1 and 2 are small enough to find by trying. Case 3 is not: the beam tips the same way for most
  of what can be built, the pile is a walk away, and since one block moved changes the count by at
  most ten, no single move turns case 2's answer into case 3's. Seen as a rule (blocks times seats
  match on both arms), it takes one trip's planning. The cases are seeded, from their own stream of
  numbers, so the chapter's layout keeps all of its draws.
- **Checked.** `physics_core::beam` tests, for every seed: case 3 has several balancing arrangements
  among everything the pile and the seats allow, but few compared with the rest; no single move from
  any of case 2's answers balances case 3; the pile is at least eight metres from the nearest seat.
- **Wake.** After case 3 holds, the beam's quartz and its lamp light, and a short channel of quartz
  lights from the beam to the road, where it joins the inlay. No letterbox and no camera: it happens
  while the player watches. Vernier says the `done` line, and the page is written.
- **Afterwards.** The blocks stay movable and releases still answer against case 3's load.
- **Page.** *A rule is a guess until it predicts*: a pattern noticed in a few cases is a guess about
  all of them; test it on a case not tried yet; a failed prediction says the rule is wrong or
  incomplete; change one thing at a time while looking for it. The picture is a ball bouncing on a
  floor, each bounce rising to the same fraction of the one before, with the next bounce's height
  marked before the ball gets there. It is not a seesaw on purpose: a picture of balance would give
  the beam's rule away, and the *Balance* page belongs to chapter 2.1. Quiz: which test checks a
  guessed rule (change one thing); what to do when a prediction fails; the best test of a rule (a case
  not tried yet).
- **Vernier.** A remark when the player first walks near while it sleeps, and another after it wakes.
  It reacts to a release in a short line (pleased when the beam holds, otherwise a nudge to look at
  which end went down), and says the `done` line at the wake. In conversation it knows the beam exists
  and must not be solved for the player, nothing more.

## Specification: 1.2 First Light

Design only; nothing here is in code yet. [What it needs first](#what-12-needs-before-it-can-be-built)
lists what the game lacks. The figures for guessing and for the player's own errors come from a
prototype of the draws below, run over 3,000 seeds, and the prototype isn't in the repository. Tests in
`physics_core` have to confirm them when the chapter is built.

**The chapter in one paragraph.** The sun is going down, the skiff across the bay lies dark, and the
only power the castaway owns is the pack of emergency cells in the wreck, which Vernier's backup is
running on. A second branch of the road loops round the landing site. The player wakes the builders'
machines that move current along it, gives it the cells, finds out what they can really deliver, and
lights the skiff from across the water. Each job done takes the island one step further into the night.

**What the player finds out.** Three numbers of this world, each the player's own measurement and each
pinned in the notebook like `g`:

| Name | What it is | Found at | Used at |
|---|---|---|---|
| `rm` | resistance of one metre of the builders' dark stone, in ohm/m | puzzle 1 | puzzles 2 and 5 |
| `emf` | voltage of the cells with nothing drawing on them, in V | puzzle 4 | puzzle 5 |
| `rc` | the cells' own resistance, in ohm | puzzle 4 | puzzle 5 |

### Beside chapter 1.1

Chapters 1.1 and 1.2 are open at the same time, and the player can move between them whenever they like.

- **When it opens.** Once 1.1's tutorial is passed, because the supply rail teaches how every station
  works. From the marker the light then runs two ways: along the rail to the crawler, as now, and back
  past the wreck to 1.2's first machine. Vernier names both jobs and says that either can come first.
- **Nothing is shared but the skiff.** No puzzle of 1.2 needs `g` or a page from 1.1 beyond
  *Measurements carry units*, and no puzzle of 1.1 needs anything from 1.2. Each chapter has its own
  stage, charges and wakes. A wake of one never changes the machines of the other.
- **The skiff takes its parts in any order.** The helm (1.1) and the lamps (1.2) each settle into a
  skiff that may or may not have the other already. The closing lines of both chapters, and the remarks
  near the skiff and the wreck, need a version for each case. Remarks have to be able to name a puzzle
  of the other chapter.
- **What comes next.** The dock shows both goals. Vernier's beam points on in the chapter the player
  last worked in, and to the other one when that is finished.

### Day into night

The light follows 1.2, one step for each of its puzzles solved. Chapter 1.1 doesn't move it, so a player
who does 1.1 first plays all of it in the afternoon, and one who starts with 1.2 crosses the bridge at
night.

| 1.2 puzzles solved | Light | What is different |
|---|---|---|
| 0 | Afternoon | as in 1.1 now |
| 1 | Late afternoon | the sun is lower and golder, and the shadows longer |
| 2 | Sunset | the sun is on the horizon, red on the water; the harbour lamp has just come on |
| 3 | Dusk | the sun has gone; the west still glows, and the quartz begins to stand out |
| 4 | Late dusk | deep blue, with the first stars; the lamps throw pools of light |
| 5 | Night | stars, and the ringed giant for a moon; the way, the lamps and the skiff are the brightest things in view |

- **It moves in the wakes.** The sky changes while the wake after a pass plays, so the player sees the
  sun go down as the machine lights. Skipping the wake skips to the new light. It never moves at any
  other time, and a loaded save starts in the light its count gives. After 1.2 it stays night until a
  later chapter's story moves it, so chapters 1.3 to 1.6 have to read well at night too.
- **Every puzzle reads the same in all six.** Any station of 1.1, and any replay, can now happen at
  night, so night is bright: the giant lights the ground a cool blue, and everything is as easy to make
  out as on an overcast day. In every light the orange paint is still the first thing the eye finds, and
  the pins, the afterimages and the ruler's line stay plain against the ground. The `look` script has to
  photograph each station's view in all six before the chapter ships.
- **In the data.** `light` moves from the chapter to the tier, as a list: the light for each count, and
  the chapter whose puzzles are counted.

### The world of the chapter

- **Where it is.** On the south island, in a loop round the landing site, where 1.1 has nothing. From
  the west end of the supply rail the branch goes to the pile and the long bar (south-west of the
  wreck), up the west shore to the harbour lamp, east along the shore of the bay over the break to the
  cradle and the stand, then back past the wreck to the rail. No station is more than about 65 m on foot
  from where the castaway starts.
- **The skiff is in sight.** From the stand the player looks straight across the bay to the skiff on its
  slipway, so the capstone can light it without the player having been there.
- **What the place asks for.** The bay between the landing site and the skiff stays open: the stand's
  lamps keep east of the line from the wreck to the skiff, and the harbour lamp keeps west of the line
  to the main hull. Nothing goes south of the rail east of the pile, where the rail's test cameras
  stand.
- **Checked.** The island was generated with these sites added for 200 seeds, at break widths of 24, 29
  and 34 m. Every site is flat and can be walked to from the start, both views are clear, and the ground
  and the pins of every 1.1 site are unchanged, so saves from 1.1 stay good. Island tests have to hold
  all of this once the sites are in the code.
- **Dark stone.** The builders' conductor: a near-black stone, cut in bars one block wide and one block
  high, always set in pale stone, which carries nothing. A bar's resistance is `rm` times its length.
  `rm` is drawn per save, 0.30 to 0.80 ohm/m. It is a new material, modelled on graphite-rich rock, and
  Vernier's tables have never heard of it: its resistivity in the handbook's materials table reads "not
  measured yet" until puzzle 1 is passed, then shows the player's own value.
- **Seeing a current.** While a circuit is closed, motes of light drift along its conductors from the
  source's positive side round to its negative side, at a speed in proportion to the current. They are
  as close together everywhere in a loop, so nothing looks used up on the way. Quartz in the path
  brightens with the power. This is a picture: the page on current says that real charges drift far more
  slowly.
- **The builders still give no numbers.** The rating plates are the castaway's, in orange, as at the
  ledge launcher. The cable and the fuses came from the ship and are printed with their own.

### The meter

The chapter's instrument, brought out with `V` as the ruler is with `R`, and put away by the same
things.

- **Voltage:** click two pinned contacts. **Current:** click one conductor. Both read to 0.01, take one
  reading at a time and offer it to the notebook (`v1`, `i1`), as the ruler does.
- **No resistance setting.** That range burned out in the crash, so the player gets every resistance
  from `V / I`, the way the stopwatch gives a time and never `g`.
- It reads the circuit as it stands at that moment. With nothing closed, the current is zero, and the
  voltage across the cells is their `emf`.
- It is put away during a test, like the ruler. Between tests the job's own circuit stands open, and
  only what a puzzle's **Investigate** line names can be read, so a miss can't be measured into an
  answer.

### Puzzle 1 — The long bar

- **Story.** The light that ran back past the wreck stops at a stack of pale and dark stone rounds, with
  a bar of dark stone running on from it under the road. Vernier has never met this stone. Pass: the
  first stretch of the branch is lit, and Vernier has a number for it.
- **Wakes.** The quartz along the bar, end to end; then the light runs on to the harbour lamp.
- **Purpose.** Voltage, current and Ohm's law, with one step beyond `V = I R`: resistance grows with
  length.
- **Brief.** The pile pushes current through whatever is joined to it, at exactly the voltage it is
  told. Set the voltage that drives the rated current through the long bar.
- **Investigate.** The pile idles at a low voltage through a short sample of the same bar, set beside
  it. Meter: the voltage across the sample and the current through it. Ruler: the sample's length `a`
  and the long bar's length `b`, both whole metres. The plate gives the rated current, with a button to
  note it (`i0`).
- **Try it first.** "The pile pushes twice as hard on the same bar. What happens to the current?" Stays
  the same / doubles / more than doubles. The sample at its idle voltage, then at twice that, with the
  motes running twice as fast. Then the same voltage across a sample twice as long, with the motes at
  half the speed: this is where the player sees that resistance grows with length. Writes *Electric
  current*, *Voltage* and *Ohm's law*.
- **Predict.** Enter the pile's voltage. The pile goes up to 60 V; more is refused for free.
- **Pass.** The current is within 1.5 % of the rated one, and the bar's quartz lights along its whole
  length. A miss says which way: too little current leaves the bar glimmering, too much makes the pile
  let go. The player's `rm`, which is their voltage divided by `i0 b`, then goes to the notebook.
- **Relations.** `rm = v / (i a)` for the sample; `V = i0 rm b`.
- **Design of the numbers.** The sample is 2 or 3 m and idles at 2 to 4 V, the bar is 5 to 8 m, the
  rated current 4 to 8 A in half amps. Draws whose answer is outside 10 to 45 V are drawn again. The
  player's own readings give the answer to 0.6 % at worst.
- **Guessing.** Halving the pile's range after each miss takes 5.7 tests on average, and is done within
  three in 9 % of saves.
- **Gates.** It requires 1.1's tutorial, and puzzle 2 requires it.

### Puzzle 2 — The harbour lamp

- **Story.** A tall lamp of the builders' on the west shore, facing the strait, with the sun getting low
  behind it. Pass: it lights the shore as the sun reaches the horizon, and the player sees where the
  road beyond it is broken.
- **Wakes.** The harbour lamp; then the light runs on, and stops at the near post of the break.
- **Purpose.** A series circuit, and power as `V I`.
- **Brief.** The pile now holds a steady voltage, too high for the lamp. The bar beside the lamp has a
  sliding contact, so more or less of it can be put in the lamp's path. Set how many metres of bar the
  current goes through, so that the lamp runs at its rating.
- **Investigate.** Meter: the voltage the pile holds (`Vs`). The lamp's plate: its rated voltage `VL`
  and power `PL`. `rm` is in the notebook.
- **Try it first.** "The current goes through the bar and then the lamp. Where is it largest?" Before
  the bar / between the bar and the lamp / after the lamp / the same everywhere. The meter is clipped on
  at each place in turn. Then the contact slides, and the lamp brightens as the voltage across it and
  the current through it both rise. Writes *Series circuits* and *Electrical power*.
- **Predict.** Enter the length of bar in the path. The bar is 24 m long; more is refused for free.
- **Test.** The contact grinds along to the length entered and the circuit closes.
- **Pass.** The lamp's current is within 1.5 % of its rating, and it burns steadily. A miss says only
  that the lamp is too dim, or that it flares and shuts itself off.
- **Relations.** `I = PL / VL`; the bar takes the voltage the lamp doesn't, so `x = (Vs − VL) / (I rm)`.
- **Design of the numbers.** `Vs` is 24 to 36 V, the lamp 9 to 14 V and 30 to 80 W. Draws are kept when
  the lamp takes 2.5 to 6 A and the answer is 5 to 21 m. The lamp is a plain resistance, `VL² / PL`.
  Dividing the whole of `Vs` by the current, as if the lamp weren't there, is at least 20 % out. An `rm`
  as far out as puzzle 1 allows moves the lamp's current by 1.2 % at most, so a pass there is always
  good enough here.
- **Guessing.** 4.9 tests on average, within three in 15 % of saves.
- **Gates.** Puzzle 3 requires it.

### Puzzle 3 — The break

- **Story.** A slip has carried a stretch of the shore road down towards the bay, with the bar and the
  quartz in it. Beyond it the road goes on, dark. A reel of the ship's own cable lies by the near post,
  thrown clear of the wreck. Pass: the castaway's cable carries the builders' light, and Vernier is
  rather proud of it.
- **Wakes.** The road past the break, then the cradle at its end.
- **Purpose.** The resistance of a wire from its material, length and thickness, and the voltage lost
  along it. This is the chapter's "build, then compute" (see the game design).
- **Brief.** The near post passes on exactly the voltage it is told, up to the top painted on it. Lay
  cable across the break, then set the near post so that the far post gets the voltage it needs.
- **Laying cable.** Take the end from the reel by the near post (`F`), walk it over the slip and fix it
  to the far post (`F`). That is one run: a cable with two cores, one for the current going out and one
  for it coming back. The posts take up to four runs side by side, and the reel holds four. A run can be
  taken off again, and the save keeps how many are laid. The slip is rough ground, down four blocks in
  the middle and up again in single steps, so each run costs one crossing on foot.
- **Investigate.** Ruler: post to post (`L`, whole metres). The reel's plate: the cross-section of one
  core, 1.5 or 2.5 mm². The handbook's materials table: copper's resistivity, needed here for the first
  time. The far post's plate: the voltage it needs and the current it draws there. The near post's
  plate: its top voltage.
- **Try it first.** "The same lamp on the same supply, joined by a short cable and then by a long one.
  How does it look on the long one?" Brighter / the same / dimmer. Then a second cable is laid beside
  the long one, and the lamp gains some of it back. Writes *Resistance of a wire*.
- **Build, then compute.** Work out how many runs bring the voltage under the near post's top, lay them,
  then enter the voltage for the runs laid. More runs than needed also work, for a different voltage,
  and cost only the walk. A voltage above the top is refused for free, so too few runs show up as soon
  as the right voltage for them is entered. With no run laid the test is refused.
- **Pass.** The far post gets its voltage within 2 %. A miss says that the light died along the road, or
  that the post shut itself against too much.
- **Relations.** One run is `2 L` of core, so `R = ρ 2L / A`; `n` runs side by side have `n` times the
  copper, so `R / n`; `V = Vn + In R / n`.
- **Design of the numbers.** The break is 24 to 34 m wide; the post needs 18 to 24 V at 8 to 14 A. One
  run is 0.33 to 0.77 ohm. The top voltage sits halfway between what two neighbouring counts of runs
  need, at least 2 % from both, so that two or three runs are the fewest that will do (two in 58 % of
  saves). Forgetting the way back is always at least 3 % out, for every count that works.
- **Guessing.** 7.0 tests on average, and never within three.
- **Gates.** Puzzle 4 requires it.

### Puzzle 4 — What the cells can give

- **Story.** The machine past the break is a cradle, and it's empty. The branch needs something in it
  that can hold a charge, and all we have is the pack Vernier is running on. It's Vernier who suggests
  it. The player lifts the pack out of the wreck and carries it to the cradle, with Vernier aboard.
  Pass: Vernier knows what its own cells can do, and the news is worse than its log says.
- **Wakes.** The last stretch of the branch, from the cradle back past the wreck to the rail, which
  closes the loop. Then the stand rises out of the ground beside the cradle.
- **Purpose.** A real supply: its voltage drops as more current is drawn, as if a resistance were sealed
  inside it.
- **Fetching the pack.** The wreck is about 25 m from the cradle. Nothing is measured on the way, and
  the pack can be put down and picked up like a block. Vernier has a remark for being carried.
- **Brief.** Set the pack in the cradle and find out what it can deliver: its voltage with nothing
  drawing on it, and its own resistance.
- **Investigate.** The cradle's tray takes one to four blocks of dark stone in a row (`F`), from a stack
  of four beside it. Each is one metre of bar. The cells drive a current through whatever is in the
  tray. Meter: the voltage across the pack and the current, with the tray empty and with any load.
- **Try it first.** "The cells light one lamp, and a second is joined beside it. What happens to the
  voltage across the cells?" It rises / stays the same / drops. It drops, the first lamp dims a little,
  and so does Vernier's eye. Writes *Cells have resistance too*.
- **Predict.** Enter `emf` and `rc`. An empty cradle is refused for free.
- **Test.** The machine draws 4 A from the cells and then 18 A, through bars of its own. Beside the
  cradle stands a column of quartz with a stone pointer. For each load the pointer moves to the voltage
  the player's two numbers imply, and the light climbs to the voltage there is. At 18 A Vernier's eye
  goes dim until the load comes off.
- **Pass.** Light and pointer agree within 1 % at both loads. A miss says at which load they parted, and
  whether the light stood above or below the pointer.
- **Relations.** `V = emf − I rc`. With the tray empty `V = emf`; two different loads give two linear
  equations, which is the other way to do it.
- **Design of the numbers.** `emf` is 24 to 32 V and `rc` 0.40 to 1.00 ohm, drawn together with puzzle
  5's numbers. One block in the tray draws up to 43 A, two up to 30 A. The player's readings give both
  voltages to 0.2 %.
- **Guessing.** The meter gives `emf` outright. Halving a range of 0 to 3 ohm for `rc` takes 6.5 tests
  on average, within three in 3 % of saves.
- **Gates.** Puzzle 5 requires it.

### Puzzle 5 — First light (capstone)

- **Story.** Three lamps on a stand by the water, one pack, and the skiff a dark shape across the bay.
  Pass: the skiff lights up, and night falls. The pack stays in the cradle, where Vernier lives until
  the crossing (1.7).
- **Wakes.** The light runs from the stand down the shore and on under the bay, a line of quartz on its
  bed that shows through the water, with the camera following it over to the slipway. The skiff's three
  lamps come on (bow and both sides), then its power loop: the quartz along the gunwales, from the stern
  round the bow and back. This is the way's own light, as in every wake, so nobody has to work out a
  voltage lost under the bay. With the branch closed, the pile keeps the cells charged, and Vernier
  notices.
- **Brief.** On the stand, join the three lamps to the cells, choose a fuse, and set the sliding contact
  so that every lamp runs at its rating.
- **The stand.** A stone table with two copper rails along it, one from the cells through the fuse and
  the bar, and one back to them. Between the rails stand the three lamps in a row, each with a contact
  on its left and on its right. There are eight gaps a copper bar fits: from the first rail to each
  lamp's left contact, from each lamp's right contact to the second rail, and between neighbouring
  lamps. Six bars lie beside it. The bar of dark stone has a sliding contact, as at the harbour lamp,
  and is 12 m long.
- **Investigate.** The lamps' plates: one voltage `VL` for all three, and two different powers, a bright
  one for the bow and a pair for the sides. The ship's fuses, one each of 5, 10, 20 and 40 A, printed
  with their rating. `rm`, `emf` and `rc` are in the notebook.
- **Try it first.** "Two equal lamps on one supply: first one after the other, then side by side. When
  are they brighter?" One after the other / side by side / the same. Then a bar falls across the lamps
  and the fuse in the path goes. Writes *Parallel circuits* and *Fuses*.
- **Build, then compute.** Lay the bars (`F`), put a fuse in the holder (`F`), then enter the length of
  bar in the path.
- **Test.** The loop closes and the lamps come up. If each is right, the stand lays a bar of its own
  across them, as a fault would, and the fuse has to blow.
- **Pass.** Every lamp's current is within 3 % of its rating, and the fuse holds while they burn and
  blows when they are bridged. A miss names what happened first: which lamps were dim, too bright or
  dark, that the fuse blew as the loop closed, or that it held with the lamps bridged until the stand
  cut the loop. A stand with no fuse, or with no way round, is refused for free.
- **Relations.** Side by side, every lamp has the voltage `VL`, so `I = (P1 + P2 + P3) / VL`. Round the
  loop, `emf = I (rc + rm x) + VL`, so `x = ((emf − VL) / I − rc) / rm`. With the lamps bridged the
  current is `emf / (rc + rm x)`, and the fuse's rating has to lie between the two.
- **Judged as a network.** The simulator solves whatever is laid, short circuits included. Of the 247
  ways to lay up to six bars, two light every lamp properly at some length of bar. One is the ladder.
  The other is a ladder too, with the middle lamp joined the other way round, and a lamp doesn't mind
  which way the current runs. Three in a row never get more than 65 % of the bow lamp's current.
- **Design of the numbers.** The lamps are 10 to 14 V, the bow lamp 50 to 90 W and the sides 20 to 40 W
  each, which makes 6 to 17 A. Draws are kept when the answer is 1.0 to 6.5 m and exactly one fuse lies
  between the two currents, with at least 10 % to spare on each side (the 10 A fuse in 74 % of saves,
  otherwise the 20 A). Leaving out `rc` is at least 8 % out. If every earlier constant is as far out as
  its pass allows, the lamps are 2.3 % out at worst, so the tolerance is 3 %.
- **Guessing.** With the wiring already right, halving the bar and swapping the fuse takes 4.7 tests on
  average, within three in 21 % of saves. The wiring comes on top of that.

### Side-machine: the matching lamp

Id `1.2.s1`. It replaces the sketch in the table of planned side-machines, and follows "Side-machines"
in the game design.

- **The machine.** Two small lamps side by side. One burns at a brightness the machine sets. The other
  is fed through four sockets in the ground, and each socket takes one block of stone from a pile of
  twelve: three each of four kinds, told apart by their bands (rust, violet, pale and black). Which kind
  carries how well is drawn per save. One socket, also drawn, isn't on the lamp's path at all, and what
  stands in it makes no difference.
- **The job.** Fill the four sockets so that the second lamp matches the first, then close the path at
  the console. The result is one line: brighter than the other lamp, dimmer, or matched. Three matches,
  each at a new brightness, wake it.
- **Why it can't be fiddled.** The kinds resist as 1, 2, 4 and 7 (in the machine's own units), and what
  counts is the sum over the three sockets on the path. Of the 252 ways to fill the sockets, at most one
  in ten matches the last brightness, and none of them is a single swap away from an answer to the one
  before. Changing one block at a time finds the idle socket and the order of the stones quickly.
  Changing two at once can't tell which of them did it.
- **Page.** *Change one thing at a time*: if two things change and the result does too, either could be
  the cause; keep everything else the same; finding that something makes no difference is a result as
  well. The picture is two pots of seedlings on a windowsill, then a third that differs in both light
  and water. It gives no relation from the chapter.
- **Wake.** As the beam's: its quartz and lamp, then a path to the road.
- **Where.** By the bay's shore, between the beam and the bridge road.

### Handbook pages: Earth pictures and quizzes

| Page | Written by | Picture | Quiz |
|---|---|---|---|
| *Electric current* | 1, experiment | people through a turnstile, counted each second | charge over time; the current in two places of one loop; charges drift slowly, yet the lamp lights at once |
| *Voltage* | 1, experiment | a ski lift raising skiers, who give the height back on the way down | energy for each unit of charge; what a 12 V battery gives 2 C; voltage is between two points |
| *Ohm's law* | 1, experiment | a dimmer turned in even steps, the current rising in even steps | `V = I R` each way round; half the resistance |
| *Series circuits* | 2, experiment | an old string of tree lights that all go out with one bulb | current is the same all along; voltages add; total resistance |
| *Electrical power* | 2, experiment | a kettle and a phone charger on two meters | `P = V I`; the current of a 60 W lamp at 12 V; twice the current through the same resistance is four times the power |
| *Resistance of a wire* | 3, experiment | a garden hose, short and long, thin and thick | twice the length; twice the cross-section; why an extension lead warms up |
| *Cells have resistance too* | 4, experiment | a car's headlights dimming as the starter turns | voltage with nothing connected; `V = emf − I r`; why old batteries fail under load first |
| *Parallel circuits* | 5, experiment | the lamps of a house, one switched off while the rest stay lit | voltage is the same; currents add; adding a branch lowers the total resistance |
| *Fuses* | 5, experiment | a toaster with a short, and the fuse box in the hall | where a fuse goes; too small a rating; too large a rating |

### What 1.2 needs before it can be built

In this order; each step can be merged by itself.

1. **Two chapters open at once.** The game loads chapter 1.1 by name, counts stations with one constant
   (`PUZZLES`), and works out what is awake from one number, the count of solved puzzles. It needs a
   list of chapters with a stage for each; puzzles that can require one from another chapter; a wake
   that sends the light two ways; Vernier, the dock, the save slots and the handbook working over every
   open chapter; and a `Ch2Layout` drawn from the save's seed by its own generator (as the beam's
   numbers are, so that `Ch1Layout` doesn't change). Saves at version 2 must load, with 1.2 untouched
   and open if the tutorial is done.
2. **`physics_core::circuit`.** A solver for resistances and supplies joined at nodes, tested against
   series and parallel results in closed form. It decides puzzles 1 to 5, and later the circuits of tier
   2.
3. **The meter**, with pins for contacts and conductors, and a current of motes along a path.
4. **The six lights**, with a way to step through them in a running game, and 1.1 checked in each.
5. **Puzzle 1 from end to end**, with dark stone. This is the point to play it and decide whether the
   loop holds up outside mechanics.
6. **Puzzles 2 to 5** in order. New things to carry: a cable's end, the pack, dark stone blocks, copper
   bars and fuses. Each placed answer gets its guesser test.
7. **The side-machine**, any time after 5.

For the tutor: `V`, `x`, `emf`, `rc`, the number of runs and the fuse's rating are answers to guard,
each with its unit. Plates, prints and the copper row of the materials table are known numbers. `rm`,
`emf` and `rc` become known once they are pinned. The wiring is an arrangement, which the filter can't
guard (the beam has the same gap), so the policy has to say that Vernier doesn't tell the player which
gaps to fill.

## Planned: side-machines in tier 1

One per chapter, each with a method page. The beam is built and 1.2's is designed above. The rest are
direction only.

| Chapter | Method page | Idea | Sketch |
|---|---|---|---|
| 1.1 | *A rule is a guess until it predicts* | balance (2.1, by feel) | the beam (built) |
| 1.2 | *Change one thing at a time* | a lamp's brightness | the matching lamp (designed; see [the specification](#side-machine-the-matching-lamp)) |
| 1.3 | *Repeat and take the spread* | sliding | the same block slid down a builders' chute again and again stops in a spread of places: place the catcher where most of them land |
| 1.4 | *Estimate before you measure* | heat flow | a row of stones warming from a quartz hearth: guess which reaches warm first, then watch |
| 1.5 | *Look for what stays the same* | conservation | a builders' water clock: arrange its vessels so the level ends where it started |
| 1.6 | *Check the extremes* | focusing (2.5, by feel) | a quartz lens sliding on a stone rail between a lamp and a stone screen: move the lens to sharpen the spot across three screen distances, feeling out how close and distant objects behave |

## Planned: 1.3 The Haul, place the catcher

Direction only; chapter 1.3 has no puzzles in code yet. It is the third "doing it with your hands"
pattern (see the game design): the setting is fixed, and the answer is where the player carries the
target.

- A sled is pushed onto a level run (or a ramp) by a fixed launcher, and friction brings it to rest.
  The push is read off a plate. The player places the stop block where the sled will stop, in a row
  of slots along the run.
- It needs a friction simulator in `physics_core`, tested against closed form; the row of slots, as
  another `carry::Slot` (the cart and the jack frame are the ones built); and a
  guesser test (see "What makes guessing a bad strategy").
- A row of slots alone is a handful of options, the trap the first stacking version fell into: a guesser
  found it in 2.8 tests. So make the slots fine and the target tight, or combine the placement with a
  calculated value: the friction coefficient, measured first from the tilt at which the sled slips.
