//! Chapter 1.2, First Light: its seeded numbers, how its five puzzles are judged, their worked
//! solutions, their demonstrations, and what the meter reads.
//!
//! Every verdict comes from [`crate::circuit`], which solves whatever is joined up, so a wrong value or
//! a wrong wiring does what it would do in the world. The dispatch from a puzzle's kind is in
//! [`crate::puzzle`], beside chapter 1.1's.

use crate::circuit::Circuit;
use crate::demo::DemoPlayback;
use crate::materials::Material;
use crate::puzzle::{Answer, Comparison, Given, InputSource, InputSpec, Inputs, Outcome, Playback, PuzzleKind, Rng, Solution};
use crate::units::{Dim, Quantity, sig};
use serde::{Deserialize, Serialize};

/// Fraction by which the long bar's current may differ from the rated one.
pub const BAR_TOLERANCE: f64 = 0.015;
/// Fraction by which the harbour lamp's current may differ from its rating.
pub const LAMP_TOLERANCE: f64 = 0.015;
/// Fraction by which the far post's voltage may differ from what it needs.
pub const BREAK_TOLERANCE: f64 = 0.02;
/// Fraction by which the player's prediction of the cells' voltage may differ from it, at each load.
pub const CELLS_TOLERANCE: f64 = 0.01;
/// Fraction by which each lamp's current on the stand may differ from its rating.
pub const STAND_TOLERANCE: f64 = 0.03;

/// Highest voltage the pile gives, V.
pub const PILE_TOP: f64 = 60.0;
/// Length of the sliding bar beside the harbour lamp, m.
pub const LAMP_SLIDE: u32 = 24;
/// Length of the sliding bar at the stand, m.
pub const STAND_SLIDE: u32 = 12;
/// Runs of cable the posts take, and the reel holds.
pub const MOST_RUNS: u32 = 4;
/// Blocks of dark stone the cradle's tray takes, and the stack beside it holds.
pub const MOST_TRAY: u32 = 4;
/// Copper bars lying beside the stand.
pub const COPPER_BARS: u32 = 6;
/// The currents the cradle draws in its test, A.
pub const CELL_LOADS: [f64; 2] = [4.0, 18.0];
/// The ship's fuses, by rating in A.
pub const FUSES: [u32; 4] = [5, 10, 20, 40];

/// The stand's contacts as nodes of its circuit: the two rails, then each lamp's left and right.
pub const SUPPLY_RAIL: usize = 0;
pub const RETURN_RAIL: usize = 1;
/// The gaps a copper bar fits, as the two contacts each joins. The first three run from the supply rail
/// to each lamp's left contact, the next three from each lamp's right contact to the return rail, and the
/// last two between neighbouring lamps.
pub const GAPS: [(usize, usize); 8] = [(0, 2), (0, 4), (0, 6), (3, 1), (5, 1), (7, 1), (3, 4), (5, 6)];
/// The wiring that puts the three lamps side by side: a bar in each gap to a rail.
pub const LADDER: u32 = 0b0011_1111;
/// Which of the stand's three lamps is the bow lamp (the others are the side lamps).
pub const BOW: usize = 1;

/// The node of a lamp's left contact; its right contact is the next one.
pub fn lamp_left(lamp: usize) -> usize {
    2 + 2 * lamp
}

/// The meter shows hundredths of a volt and of an ampere.
pub fn metered(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// The seeded numbers of chapter 1.2, drawn from their own stream so that chapter 1.1 keeps every one
/// of its draws.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ch2Layout {
    /// Resistance of one metre of the builders' dark stone bar, ohm/m.
    pub rm: f64,

    /// Puzzle 1: length of the sample, m.
    pub sample: u32,
    /// Puzzle 1: length of the long bar, m.
    pub bar: u32,
    /// Puzzle 1: voltage the pile idles at, V.
    pub idle: f64,
    /// Puzzle 1: the long bar's rated current, A.
    pub bar_amps: f64,

    /// Puzzle 2: voltage the pile holds for the lamp, V.
    pub held: f64,
    /// Puzzle 2: the harbour lamp's rated voltage and power, V and W.
    pub lamp_volts: f64,
    pub lamp_watts: f64,

    /// Puzzle 3: width of the break, post to post, m.
    pub gap: u32,
    /// Puzzle 3: cross-section of one core of the cable, mm^2.
    pub core: f64,
    /// Puzzle 3: voltage the far post needs, V, and the current it draws there, A.
    pub far_volts: f64,
    pub far_amps: f64,
    /// Puzzle 3: the near post's top voltage, V.
    pub post_top: f64,

    /// Puzzles 4 and 5: the cells' voltage with nothing drawing on them, V, and their own resistance, ohm.
    pub emf: f64,
    pub rc: f64,

    /// Puzzle 5: the rated voltage of all three lamps, V, and the powers of the bow lamp and of each side
    /// lamp, W.
    pub stand_volts: f64,
    pub bow_watts: f64,
    pub side_watts: f64,
}

/// Round to a whole number of `1/parts`.
fn to(value: f64, parts: f64) -> f64 {
    (value * parts).round() / parts
}

impl Ch2Layout {
    pub fn generate(seed: u64) -> Self {
        let mut rng = Rng::new(seed ^ 0xF125_7116_0000_0012);
        let rm = to(rng.range(0.30, 0.80), 1000.0);

        let (sample, bar, idle, bar_amps) = loop {
            let draw = (rng.int(2, 3), rng.int(5, 8), to(rng.range(2.0, 4.0), 10.0), to(rng.range(4.0, 8.0), 2.0));
            let needed = draw.3 * rm * draw.1 as f64;
            if (10.0..=45.0).contains(&needed) {
                break draw;
            }
        };

        let (lamp_volts, lamp_watts, held) = loop {
            let volts = rng.int(9, 14) as f64;
            let watts = 5.0 * rng.int(6, 16) as f64;
            let held = to(rng.range(24.0, 36.0), 2.0);
            let amps = watts / volts;
            let length = (held - volts) / (amps * rm);
            if (2.5..=6.0).contains(&amps) && (5.0..=21.0).contains(&length) {
                break (volts, watts, held);
            }
        };

        let (gap, core, far_volts, far_amps, post_top) = loop {
            let gap = rng.int(24, 34);
            let core = if rng.int(0, 1) == 0 { 1.5 } else { 2.5 };
            let volts = rng.int(18, 24) as f64;
            let amps = rng.int(8, 14) as f64;
            let one = run_ohms(gap, core);
            let need = |runs: u32| volts + amps * one / runs as f64;
            let fewest = rng.int(2, 3);
            let top = to((need(fewest - 1) + need(fewest)) / 2.0, 10.0);
            let clear = (need(fewest - 1) - top) / top >= 0.02 && (top - need(fewest)) / top >= 0.02;
            // Leaving out the way back has to fail with every number of runs that works.
            let honest = (fewest..=MOST_RUNS).all(|n| amps * one / n as f64 / 2.0 / volts > 0.03);
            if clear && honest && need(1) < 40.0 {
                break (gap, core, volts, amps, top);
            }
        };

        let (emf, rc, stand_volts, bow_watts, side_watts) = loop {
            let emf = to(rng.range(24.0, 32.0), 10.0);
            let rc = to(rng.range(0.4, 1.0), 1000.0);
            let volts = rng.int(10, 14) as f64;
            let bow = 5.0 * rng.int(10, 18) as f64;
            let side = 5.0 * rng.int(4, 8) as f64;
            let amps = (bow + 2.0 * side) / volts;
            let length = ((emf - volts) / amps - rc) / rm;
            if !(1.0..=6.5).contains(&length) {
                continue;
            }
            let bridged = emf / (rc + rm * length);
            let between: Vec<f64> = FUSES.iter().map(|f| *f as f64).filter(|f| (amps..=bridged).contains(f)).collect();
            if let [fuse] = between[..]
                && fuse / amps >= 1.1
                && bridged / fuse >= 1.1
            {
                break (emf, rc, volts, bow, side);
            }
        };

        Ch2Layout {
            rm,
            sample,
            bar,
            idle,
            bar_amps,
            held,
            lamp_volts,
            lamp_watts,
            gap,
            core,
            far_volts,
            far_amps,
            post_top,
            emf,
            rc,
            stand_volts,
            bow_watts,
            side_watts,
        }
    }

    /// Puzzle 1: the voltage that drives the rated current through the long bar.
    pub fn bar_volts_needed(&self) -> f64 {
        self.bar_amps * self.rm * self.bar as f64
    }

    /// Puzzle 2: the harbour lamp's rated current, and its resistance.
    pub fn lamp_amps(&self) -> f64 {
        self.lamp_watts / self.lamp_volts
    }
    fn lamp_ohms(&self) -> f64 {
        self.lamp_volts * self.lamp_volts / self.lamp_watts
    }

    /// Puzzle 2: the current with `length` metres of bar in the lamp's path.
    fn lamp_amps_at(&self, length: f64) -> f64 {
        let mut c = Circuit::new(3);
        c.supply(0, 1, self.held, 0.0);
        bar(&mut c, 1, 2, self.rm * length);
        let lamp = c.resistor(2, 0, self.lamp_ohms());
        c.solve().expect("the lamp limits the current").amps(lamp)
    }

    /// Puzzle 2: the length of bar that runs the lamp at its rating.
    pub fn lamp_length_needed(&self) -> f64 {
        (self.held - self.lamp_volts) / (self.lamp_amps() * self.rm)
    }

    /// Puzzle 3: resistance of one run of cable across the break, there and back, ohm.
    pub fn run_ohms(&self) -> f64 {
        run_ohms(self.gap, self.core)
    }

    /// Puzzle 3: the voltage the near post needs with `runs` laid.
    pub fn near_volts_needed(&self, runs: u32) -> f64 {
        self.far_volts + self.far_amps * self.run_ohms() / runs as f64
    }

    /// Puzzle 3: the fewest runs that bring that voltage under the near post's top.
    pub fn fewest_runs(&self) -> u32 {
        (1..=MOST_RUNS).find(|n| self.near_volts_needed(*n) <= self.post_top).expect("the draws allow some number of runs")
    }

    /// Puzzle 3: the voltage that reaches the far post. What hangs there is a plain resistance that draws
    /// its rated current at its rated voltage.
    fn far_volts_at(&self, runs: u32, volts: f64) -> f64 {
        let mut c = Circuit::new(4);
        c.supply(0, 1, volts, 0.0);
        for _ in 0..runs {
            // One run: a core out and a core back.
            c.resistor(1, 2, self.run_ohms() / 2.0);
            c.resistor(3, 0, self.run_ohms() / 2.0);
        }
        c.resistor(2, 3, self.far_volts / self.far_amps);
        c.solve().expect("the cable limits the current").volts(2, 3)
    }

    /// Puzzle 4: the cells' voltage while `amps` are drawn from them.
    pub fn cells_volts_at(&self, amps: f64) -> f64 {
        self.emf - amps * self.rc
    }

    /// Puzzle 4: the current through `blocks` of dark stone in the cradle's tray.
    fn tray_amps(&self, blocks: u32) -> f64 {
        if blocks == 0 { 0.0 } else { self.emf / (self.rc + self.rm * blocks as f64) }
    }

    /// Puzzle 5: the rated power of each of the stand's lamps, left to right.
    pub fn stand_watts(&self) -> [f64; 3] {
        let mut watts = [self.side_watts; 3];
        watts[BOW] = self.bow_watts;
        watts
    }

    /// Puzzle 5: the current all three lamps draw together at their rating.
    pub fn stand_amps(&self) -> f64 {
        self.stand_watts().iter().sum::<f64>() / self.stand_volts
    }

    /// Puzzle 5: the length of bar that runs every lamp at its rating, side by side.
    pub fn stand_length_needed(&self) -> f64 {
        ((self.emf - self.stand_volts) / self.stand_amps() - self.rc) / self.rm
    }

    /// Puzzle 5: the current with the lamps bridged and `length` metres of bar in the path.
    fn bridged_amps(&self, length: f64) -> f64 {
        self.emf / (self.rc + self.rm * length)
    }

    /// Puzzle 5: the one fuse that holds while the lamps burn and blows when they are bridged.
    pub fn stand_fuse(&self) -> u32 {
        let (amps, bridged) = (self.stand_amps(), self.bridged_amps(self.stand_length_needed()));
        *FUSES.iter().find(|f| (amps..=bridged).contains(&(**f as f64))).expect("the draws keep exactly one fuse")
    }

    /// Puzzle 5: what the stand does with bars laid as `bars` and `length` metres of dark stone in the
    /// path: the current from the cells, and each lamp's share of its rated current.
    pub fn stand_solved(&self, bars: u32, length: f64) -> (f64, [f64; 3]) {
        let mut c = stand_circuit(bars);
        let cells = c.supply(RETURN_RAIL, SUPPLY_RAIL, self.emf, self.rc + self.rm * length);
        let lamps: Vec<_> = self
            .stand_watts()
            .iter()
            .enumerate()
            .map(|(i, watts)| c.resistor(lamp_left(i), lamp_left(i) + 1, self.stand_volts * self.stand_volts / watts))
            .collect();
        let solved = c.solve().expect("the cells' own resistance limits the current");
        let watts = self.stand_watts();
        let share = std::array::from_fn(|i| solved.amps(lamps[i]).abs() / (watts[i] / self.stand_volts));
        (solved.amps(cells), share)
    }
}

/// A length of dark stone in a circuit. None at all is a plain connection.
fn bar(c: &mut Circuit, a: usize, b: usize, ohms: f64) {
    if ohms > 0.0 {
        c.resistor(a, b, ohms);
    } else {
        c.join(a, b);
    }
}

fn run_ohms(gap: u32, core_mm2: f64) -> f64 {
    Material::Copper.properties().resistivity * 2.0 * gap as f64 / (core_mm2 * 1e-6)
}

/// The stand's contacts with the copper bars in `bars` laid, before the lamps and the cells are joined on.
fn stand_circuit(bars: u32) -> Circuit {
    let mut c = Circuit::new(8);
    for (i, (a, b)) in GAPS.iter().enumerate() {
        if bars & (1 << i) != 0 {
            c.join(*a, *b);
        }
    }
    c
}

/// What stands in the cradle, as the save keeps it: blocks in the tray, and whether the pack is there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cradle {
    pub blocks: u32,
    pub pack: bool,
}

impl Cradle {
    pub fn from_saved(saved: u32) -> Self {
        Cradle { blocks: (saved & 7).min(MOST_TRAY), pack: saved & 8 != 0 }
    }
    pub fn to_saved(self) -> u32 {
        self.blocks | (self.pack as u32) << 3
    }
}

/// What stands on the stand, as the save keeps it: which gaps hold a copper bar (a bit for each of
/// [`GAPS`]), and the fuse in the holder (an index into [`FUSES`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stand {
    pub bars: u32,
    pub fuse: Option<usize>,
}

impl Stand {
    pub fn from_saved(saved: u32) -> Self {
        let mut bars = saved & 0xFF;
        // No more bars than there are, whatever a file says.
        while bars.count_ones() > COPPER_BARS {
            bars &= bars - 1;
        }
        let fuse = ((saved >> 8) & 7) as usize;
        Stand { bars, fuse: (1..=FUSES.len()).contains(&fuse).then(|| fuse - 1) }
    }
    pub fn to_saved(self) -> u32 {
        self.bars | (self.fuse.map_or(0, |f| f as u32 + 1) << 8)
    }
    pub fn laid(self, gap: usize) -> bool {
        self.bars & (1 << gap) != 0
    }
    /// Whether the bars and the lamps give the current a way from one rail to the other.
    pub fn has_a_way_round(self) -> bool {
        let mut c = stand_circuit(self.bars);
        for lamp in 0..3 {
            c.resistor(lamp_left(lamp), lamp_left(lamp) + 1, 1.0);
        }
        c.connected(SUPPLY_RAIL, RETURN_RAIL)
    }
}

/// How a test of this chapter went, for the world to show. Shares are fractions of a rated current, or
/// of a needed voltage.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum LightTest {
    /// The pile drove a current through the long bar.
    Bar { amps: f64, share: f64 },
    /// The contact went to `length` metres and the lamp's circuit closed.
    Lamp { length: f64, amps: f64, share: f64 },
    /// The near post put its voltage on `runs` runs of cable.
    Break { runs: u32, amps: f64, share: f64 },
    /// The cradle drew each load that was reached, in turn.
    Cells { loads: Vec<CellLoad> },
    /// The stand's loop closed.
    Stand { length: f64, amps: f64, shares: [f64; 3], end: StandEnd },
}

/// One of the loads in the cradle's test.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CellLoad {
    pub amps: f64,
    /// The voltage there is, and the one the player's numbers imply.
    pub volts: f64,
    pub implied: f64,
}

/// How a test of the stand ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StandEnd {
    /// The fuse went as the loop closed.
    BlewAtOnce,
    /// Some lamp was not at its rating.
    LampsWrong,
    /// The lamps were right, but the fuse held when they were bridged.
    HeldWhenBridged,
    /// The lamps were right, and the fuse went when they were bridged.
    Passed,
}

impl LightTest {
    /// How long the world takes to show it, s.
    pub fn duration(&self) -> f64 {
        match self {
            LightTest::Bar { .. } => 4.0,
            LightTest::Lamp { length, .. } => LAMP_CONTACT_TIME + length / 24.0 + 3.0,
            LightTest::Break { .. } => 4.5,
            LightTest::Cells { loads } => CELL_LOAD_TIME * loads.len() as f64 + 0.5,
            LightTest::Stand { end, .. } => match end {
                StandEnd::BlewAtOnce => 2.5,
                StandEnd::LampsWrong => 4.5,
                StandEnd::HeldWhenBridged | StandEnd::Passed => STAND_BRIDGED_AT + 2.5,
            },
        }
    }
}

/// Seconds the sliding contact at the harbour lamp takes, besides a little more for a longer way.
pub const LAMP_CONTACT_TIME: f64 = 1.5;
/// Seconds each load stays on in the cradle's test.
pub const CELL_LOAD_TIME: f64 = 3.5;
/// Seconds into the stand's test at which it bridges the lamps, once they are all right.
pub const STAND_BRIDGED_AT: f64 = 4.0;

/// One step of a demonstration: an arrangement, held for a while, and what it does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DemoStep {
    pub scene: DemoScene,
    pub seconds: f64,
    /// Current in the main path, A, for the motes. Shown on the meter only where the scene clips it on.
    pub amps: f64,
    /// Voltage across the supply, V.
    pub volts: f64,
    /// Power of the demonstration's lamps as fractions of full (0 for a lamp that isn't there).
    pub lamps: [f64; 2],
}

/// The arrangements the demonstrations go through.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DemoScene {
    /// The sample with this many metres of it between the pile's contacts.
    Sample { metres: u32 },
    /// The meter clipped on the harbour lamp's path: before the bar (0), between bar and lamp (1), after
    /// the lamp (2).
    Clipped { place: usize },
    /// The harbour lamp's contact slides to this many metres.
    Slide { metres: f64 },
    /// A small lamp on a short cable, then on a long one (`runs` of it side by side).
    Cable { long: bool, runs: u32 },
    /// This many lamps on the cells, side by side.
    OnCells { lamps: usize },
    /// Two equal lamps one after the other.
    InARow,
    /// The same two side by side.
    SideBySide,
    /// A bar falls across them and the fuse goes.
    Bridged,
}

/// Where the meter can be put: contacts for a voltage, conductors for a current. Only what a puzzle's
/// Investigate line names is here, so a miss can't be measured into an answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Contact {
    /// Either end of the sample beside the long bar.
    Sample(bool),
    /// Either side of the pile where it feeds the harbour lamp.
    Held(bool),
    /// Either side of the pack in the cradle.
    Pack(bool),
}

/// A conductor the meter can be clipped round.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Conductor {
    Sample,
    Tray,
}

impl Ch2Layout {
    /// The voltage between two contacts, as the meter shows it: its size, to hundredths. `None` if
    /// nothing joins them.
    pub fn meter_volts(&self, a: Contact, b: Contact, cradle: Cradle) -> Option<Quantity> {
        let volts = match (a, b) {
            (Contact::Sample(x), Contact::Sample(y)) => (x != y) as u8 as f64 * self.idle,
            (Contact::Held(x), Contact::Held(y)) => (x != y) as u8 as f64 * self.held,
            (Contact::Pack(x), Contact::Pack(y)) if cradle.pack => (x != y) as u8 as f64 * self.cells_volts_at(self.tray_amps(cradle.blocks)),
            _ => return None,
        };
        Some(Quantity::new(metered(volts), Dim::VOLTAGE))
    }

    /// The current through a conductor, as the meter shows it.
    pub fn meter_amps(&self, conductor: Conductor, cradle: Cradle) -> Quantity {
        let amps = match conductor {
            Conductor::Sample => self.idle / (self.rm * self.sample as f64),
            Conductor::Tray if cradle.pack => self.tray_amps(cradle.blocks),
            Conductor::Tray => 0.0,
        };
        Quantity::new(metered(amps), Dim::CURRENT)
    }
}

/// Whether a kind belongs to this chapter.
pub fn is_light(kind: PuzzleKind) -> bool {
    matches!(kind, PuzzleKind::LongBar | PuzzleKind::HarbourLamp | PuzzleKind::Break | PuzzleKind::Cells | PuzzleKind::Stand)
}

fn plural(n: u32) -> &'static str {
    if n == 1 { "" } else { "s" }
}

const NOT_THIS_CHAPTER: &str = "chapter 1.1's kinds are judged in `puzzle`";

pub(crate) fn inputs(kind: PuzzleKind) -> Vec<InputSpec> {
    let typed = |key, label, dim, unit, example| InputSpec { key, label, dim, unit, example, source: InputSource::Typed };
    let placed = |key, label, dim, unit| InputSpec { key, label, dim, unit, example: "", source: InputSource::Placed };
    match kind {
        PuzzleKind::LongBar => vec![typed("voltage", "Pile voltage", Dim::VOLTAGE, "V", "5.5 V")],
        PuzzleKind::HarbourLamp => vec![typed("length", "Bar in the path", Dim::LENGTH, "m", "2.5 m")],
        PuzzleKind::Break => vec![placed("runs", "Runs of cable", Dim::NONE, ""), typed("voltage", "Near post voltage", Dim::VOLTAGE, "V", "5.5 V")],
        PuzzleKind::Cells => vec![
            typed("emf", "Voltage with nothing drawing", Dim::VOLTAGE, "V", "v1   or   9.1 V"),
            typed("rc", "The cells' own resistance", Dim::RESISTANCE, "ohm", "0.1 ohm"),
        ],
        PuzzleKind::Stand => vec![
            placed("bars", "Copper bars laid", Dim::NONE, ""),
            placed("fuse", "Fuse", Dim::CURRENT, "A"),
            typed("length", "Bar in the path", Dim::LENGTH, "m", "0.5 m"),
        ],
        _ => unreachable!("{NOT_THIS_CHAPTER}"),
    }
}

/// What the world holds at a station, as judged values. `None` for a kind where nothing is placed.
pub(crate) fn placed_inputs(kind: PuzzleKind, placed: u32) -> Inputs {
    let mut inputs = Inputs::new();
    match kind {
        PuzzleKind::Break => {
            inputs.insert("runs".into(), Quantity::number(placed as f64));
        }
        PuzzleKind::Stand => {
            let stand = Stand::from_saved(placed);
            inputs.insert("bars".into(), Quantity::number(stand.bars.count_ones() as f64));
            inputs.insert("wiring".into(), Quantity::number(stand.bars as f64));
            inputs.insert("fuse".into(), Quantity::new(stand.fuse.map_or(0.0, |f| FUSES[f] as f64), Dim::CURRENT));
        }
        _ => {}
    }
    inputs
}

/// What stands at a station, in words for the tutor.
pub(crate) fn built(kind: PuzzleKind, placed: u32) -> Option<String> {
    Some(match kind {
        PuzzleKind::Break if placed == 0 => "no cable across the break yet".into(),
        PuzzleKind::Break => format!("{placed} run{} of cable across the break", plural(placed)),
        PuzzleKind::Cells => {
            let cradle = Cradle::from_saved(placed);
            let pack = if cradle.pack { "the pack is in the cradle" } else { "the cradle is empty" };
            format!("{pack}, {} block{} of dark stone in the tray", cradle.blocks, plural(cradle.blocks))
        }
        PuzzleKind::Stand => {
            let stand = Stand::from_saved(placed);
            let names = [
                "supply rail to left side lamp",
                "supply rail to bow lamp",
                "supply rail to right side lamp",
                "left side lamp to return rail",
                "bow lamp to return rail",
                "right side lamp to return rail",
                "left side lamp to bow lamp",
                "bow lamp to right side lamp",
            ];
            let laid: Vec<&str> = (0..GAPS.len()).filter(|g| stand.laid(*g)).map(|g| names[g]).collect();
            let fuse = stand.fuse.map_or("no fuse in the holder".into(), |f| format!("the {} A fuse in the holder", FUSES[f]));
            let bars = if laid.is_empty() { "no copper bars laid".into() } else { format!("copper bars laid: {}", laid.join(", ")) };
            format!("{fuse}; {bars}")
        }
        _ => return None,
    })
}

/// Why a station won't run a test with what stands there.
pub(crate) fn unready(kind: PuzzleKind, placed: u32) -> Option<String> {
    match kind {
        PuzzleKind::Break if placed == 0 => {
            Some("Lay a run of cable first. Take an end from the reel by the near post (F), then fix it to the far post (F).".into())
        }
        PuzzleKind::Cells if !Cradle::from_saved(placed).pack => {
            Some("The cradle is empty. Lift the pack out of the wreck (F), then set it in the cradle (F).".into())
        }
        PuzzleKind::Stand => {
            let stand = Stand::from_saved(placed);
            if !stand.has_a_way_round() {
                Some("The bars give the current no way from one rail to the other. Lay copper bars in the gaps on the stand (F).".into())
            } else if stand.fuse.is_none() {
                Some("There's no fuse in the holder, so the loop is open. Pick one up beside the stand (F) and put it in (F).".into())
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Why a station's demonstration can't run with what stands there.
pub(crate) fn demo_unready(kind: PuzzleKind, placed: u32) -> Option<String> {
    (kind == PuzzleKind::Cells && !Cradle::from_saved(placed).pack)
        .then(|| "This one runs on the pack, so set it in the cradle first. Lift it out of the wreck (F) and carry it over.".into())
}

/// Why a value of the right kind can't be used, if it can't.
pub(crate) fn refused(kind: PuzzleKind, l: &Ch2Layout, key: &str, value: f64) -> Option<String> {
    Some(match (kind, key) {
        (PuzzleKind::LongBar | PuzzleKind::Break, "voltage") if value <= 0.0 => "enter a voltage greater than zero.".into(),
        (PuzzleKind::LongBar, "voltage") if value > PILE_TOP => format!("the pile goes no higher than {PILE_TOP} V."),
        (PuzzleKind::Break, "voltage") if value > l.post_top => {
            format!("the near post goes no higher than {} V, the top painted on it.", sig(l.post_top, 3))
        }
        (PuzzleKind::HarbourLamp | PuzzleKind::Stand, "length") if value < 0.0 => "the contact can't slide off the start of the bar.".into(),
        (PuzzleKind::HarbourLamp, "length") if value > LAMP_SLIDE as f64 => format!("the bar is {LAMP_SLIDE} m long."),
        (PuzzleKind::Stand, "length") if value > STAND_SLIDE as f64 => format!("the bar is {STAND_SLIDE} m long."),
        (PuzzleKind::Cells, "emf") if value <= 0.0 => "enter a voltage greater than zero.".into(),
        (PuzzleKind::Cells, "rc") if value < 0.0 => "a resistance can't be less than zero.".into(),
        _ => return None,
    })
}

/// The measurable facts of a puzzle, with their true values.
pub(crate) fn givens(kind: PuzzleKind, l: &Ch2Layout) -> Vec<Given> {
    let given = |label: &str, value: f64, dim: Dim| Given { label: label.to_string(), quantity: Quantity::new(value, dim) };
    match kind {
        PuzzleKind::LongBar => vec![
            given("length of the sample", l.sample as f64, Dim::LENGTH),
            given("length of the long bar", l.bar as f64, Dim::LENGTH),
            given("voltage across the sample while the pile idles", l.idle, Dim::VOLTAGE),
            given("current through the sample while the pile idles", metered(l.idle / (l.rm * l.sample as f64)), Dim::CURRENT),
            given("long bar's rated current", l.bar_amps, Dim::CURRENT),
            given("highest voltage the pile gives", PILE_TOP, Dim::VOLTAGE),
        ],
        PuzzleKind::HarbourLamp => vec![
            given("voltage the pile holds", l.held, Dim::VOLTAGE),
            given("harbour lamp's rated voltage", l.lamp_volts, Dim::VOLTAGE),
            given("harbour lamp's rated power", l.lamp_watts, Dim::POWER),
            given("length of the sliding bar", LAMP_SLIDE as f64, Dim::LENGTH),
        ],
        PuzzleKind::Break => vec![
            given("distance from the near post to the far post", l.gap as f64, Dim::LENGTH),
            given("cross-section of one core of the cable", l.core * 1e-6, Dim::AREA),
            given("resistivity of copper", Material::Copper.properties().resistivity, Dim::RESISTIVITY),
            given("voltage the far post needs", l.far_volts, Dim::VOLTAGE),
            given("current the far post draws at that voltage", l.far_amps, Dim::CURRENT),
            given("near post's top voltage", l.post_top, Dim::VOLTAGE),
        ],
        PuzzleKind::Cells => vec![
            given("length of one block of dark stone in the tray", 1.0, Dim::LENGTH),
            given("smaller current of the test", CELL_LOADS[0], Dim::CURRENT),
            given("larger current of the test", CELL_LOADS[1], Dim::CURRENT),
        ],
        PuzzleKind::Stand => {
            let mut givens = vec![
                given("rated voltage of all three lamps", l.stand_volts, Dim::VOLTAGE),
                given("rated power of the bow lamp", l.bow_watts, Dim::POWER),
                given("rated power of each side lamp", l.side_watts, Dim::POWER),
                given("length of the sliding bar", STAND_SLIDE as f64, Dim::LENGTH),
            ];
            givens.extend(FUSES.iter().map(|f| given("a fuse's rating", *f as f64, Dim::CURRENT)));
            givens
        }
        _ => unreachable!("{NOT_THIS_CHAPTER}"),
    }
}

/// Which way a share of a rating misses 1: `None` within the tolerance.
fn off(share: f64, tolerance: f64) -> Option<bool> {
    ((share - 1.0).abs() > tolerance).then_some(share > 1.0)
}

/// Judge values that passed the checks.
pub(crate) fn evaluate(kind: PuzzleKind, l: &Ch2Layout, inputs: &Inputs) -> Outcome {
    let value = |key: &str| inputs[key].value;
    let volts = |v: f64| Quantity::new(v, Dim::VOLTAGE);
    let amps = |v: f64| Quantity::new(v, Dim::CURRENT);
    let outcome = |pass: bool, headline: &str, detail: String, comparisons: Vec<Comparison>, test: LightTest| Outcome {
        pass,
        headline: headline.into(),
        detail,
        // A miss says which way it went and never how far: from one reading the answer would follow.
        comparisons: if pass { comparisons } else { Vec::new() },
        playback: Playback::Light(test),
    };
    match kind {
        PuzzleKind::LongBar => {
            let mut c = Circuit::new(2);
            c.supply(0, 1, value("voltage"), 0.0);
            let bar = c.resistor(1, 0, l.rm * l.bar as f64);
            let driven = c.solve().expect("the bar limits the current").amps(bar);
            let share = driven / l.bar_amps;
            let (headline, detail) = match off(share, BAR_TOLERANCE) {
                None => ("The bar is lit", format!("The pile drove {} A through the long bar, and its quartz lit from end to end.", sig(driven, 3))),
                Some(false) => ("Barely a glimmer", "The current was smaller than the rated one, so the quartz along the bar only glimmered.".into()),
                Some(true) => ("The pile let go", "The current was larger than the rated one, so the pile let go of the bar to protect it.".into()),
            };
            let comparisons = vec![Comparison { label: "Current through the long bar".into(), expected: amps(l.bar_amps), observed: amps(driven) }];
            outcome(off(share, BAR_TOLERANCE).is_none(), headline, detail, comparisons, LightTest::Bar { amps: driven, share })
        }
        PuzzleKind::HarbourLamp => {
            let length = value("length");
            let driven = l.lamp_amps_at(length);
            let share = driven / l.lamp_amps();
            let (headline, detail) = match off(share, LAMP_TOLERANCE) {
                None => (
                    "Burning steadily",
                    format!("With {} m of bar in its path the lamp took {} A, and it burns at its rating.", sig(length, 3), sig(driven, 3)),
                ),
                Some(false) => ("Too dim", "The lamp came on dimmer than its rating, and the station opened the circuit again.".into()),
                Some(true) => ("Flared and went out", "The lamp flared brighter than its rating and shut itself off.".into()),
            };
            let comparisons = vec![Comparison { label: "Current through the lamp".into(), expected: amps(l.lamp_amps()), observed: amps(driven) }];
            outcome(off(share, LAMP_TOLERANCE).is_none(), headline, detail, comparisons, LightTest::Lamp { length, amps: driven, share })
        }
        PuzzleKind::Break => {
            let runs = value("runs").round() as u32;
            let arrived = l.far_volts_at(runs, value("voltage"));
            let share = arrived / l.far_volts;
            let (headline, detail) = match off(share, BREAK_TOLERANCE) {
                None => ("The far post took it", format!("{} V reached the far post, and the road beyond it lit.", sig(arrived, 3))),
                Some(false) => ("The light died on the way", "Too little voltage was left at the far post, and the light went out along the road.".into()),
                Some(true) => ("The far post shut", "More voltage reached the far post than it takes, so it shut itself off.".into()),
            };
            let comparisons = vec![Comparison { label: "Voltage at the far post".into(), expected: volts(l.far_volts), observed: volts(arrived) }];
            let amps = share * l.far_amps;
            outcome(off(share, BREAK_TOLERANCE).is_none(), headline, detail, comparisons, LightTest::Break { runs, amps, share })
        }
        PuzzleKind::Cells => {
            let (emf, rc) = (value("emf"), value("rc"));
            let load = |amps: f64| CellLoad { amps, volts: l.cells_volts_at(amps), implied: emf - amps * rc };
            let mut loads = Vec::new();
            let mut parted = None;
            for amps in CELL_LOADS {
                let at = load(amps);
                loads.push(at);
                if let Some(over) = off(at.implied / at.volts, CELLS_TOLERANCE) {
                    parted = Some((amps, over));
                    break;
                }
            }
            let (headline, detail) = match parted {
                None => ("Light and pointer agree", "At both loads the light climbed to the pointer and stood there.".to_string()),
                Some((amps, over)) => (
                    if amps == CELL_LOADS[0] { "Parted at the small load" } else { "Parted at the large load" },
                    format!("With {amps} A drawn from the cells, the light stood {} the pointer.", if over { "below" } else { "above" }),
                ),
            };
            let comparisons = loads
                .iter()
                .map(|at| Comparison { label: format!("Voltage at {} A", at.amps), expected: volts(at.implied), observed: volts(at.volts) })
                .collect();
            outcome(parted.is_none(), headline, detail, comparisons, LightTest::Cells { loads })
        }
        PuzzleKind::Stand => {
            let (length, fuse, bars) = (value("length"), value("fuse"), value("wiring").round() as u32);
            let (drawn, shares) = l.stand_solved(bars, length);
            let end = if drawn > fuse {
                StandEnd::BlewAtOnce
            } else if shares.iter().any(|s| off(*s, STAND_TOLERANCE).is_some()) {
                StandEnd::LampsWrong
            } else if l.bridged_amps(length) <= fuse {
                StandEnd::HeldWhenBridged
            } else {
                StandEnd::Passed
            };
            let (headline, detail) = match end {
                StandEnd::BlewAtOnce => ("The fuse blew", "The fuse blew as the loop closed, before the lamps came up.".into()),
                StandEnd::LampsWrong => ("The lamps aren't right", lamps_line(&shares)),
                StandEnd::HeldWhenBridged => (
                    "The fuse held",
                    "All three lamps burned at their rating, but with the lamps bridged the fuse held, and the stand had to cut the loop itself.".into(),
                ),
                StandEnd::Passed => ("First light", "All three lamps burned at their rating, and the fuse blew the moment they were bridged.".into()),
            };
            let watts = l.stand_watts();
            let comparisons = [("Current through the bow lamp", BOW), ("Current through each side lamp", 0)]
                .map(|(label, i)| {
                    let rated = watts[i] / l.stand_volts;
                    Comparison { label: label.into(), expected: amps(rated), observed: amps(rated * shares[i]) }
                })
                .to_vec();
            outcome(end == StandEnd::Passed, headline, detail, comparisons, LightTest::Stand { length, amps: drawn, shares, end })
        }
        _ => unreachable!("{NOT_THIS_CHAPTER}"),
    }
}

/// What the stand's lamps did, in one sentence that names each lamp that wasn't right.
fn lamps_line(shares: &[f64; 3]) -> String {
    let what = |share: f64| match off(share, STAND_TOLERANCE) {
        _ if share < 0.02 => "stayed dark",
        None => "burned at its rating",
        Some(true) => "burned too bright",
        Some(false) => "was too dim",
    };
    let many = |one: &'static str| {
        if one == "was too dim" {
            "were too dim"
        } else if one == "burned at its rating" {
            "burned at their rating"
        } else {
            one
        }
    };
    let [left, bow, right] = shares.map(what);
    if left == bow && bow == right {
        format!("All three lamps {}.", many(bow))
    } else if left == right {
        format!("The bow lamp {bow}, and both side lamps {}.", many(left))
    } else {
        format!("The bow lamp {bow}, the left side lamp {left}, and the right side lamp {right}.")
    }
}

pub(crate) fn solution(kind: PuzzleKind, l: &Ch2Layout) -> Solution {
    let answer = |key: &str, label: &str, value: f64, dim: Dim, unit: &str| Answer {
        key: key.into(),
        label: label.into(),
        quantity: Quantity::new(value, dim),
        unit: unit.into(),
    };
    let s = |v: f64| sig(v, 4);
    match kind {
        PuzzleKind::LongBar => {
            let i = metered(l.idle / (l.rm * l.sample as f64));
            let needed = l.bar_volts_needed();
            Solution {
                steps: vec![
                    format!("On the sample the meter reads v = {} V and i = {} A, so its resistance is v / i = {} ohm.", s(l.idle), s(i), s(l.idle / i)),
                    format!("The sample is a = {} m long, so one metre has rm = v / (i a) = {} ohm/m.", l.sample, s(l.idle / i / l.sample as f64)),
                    format!("The long bar is b = {} m, so its resistance is rm b = {} ohm.", l.bar, s(l.rm * l.bar as f64)),
                    format!("Ohm's law: V = i0 rm b = {} x {} = {} V.", l.bar_amps, s(l.rm * l.bar as f64), s(needed)),
                ],
                answers: vec![answer("voltage", "Pile voltage", needed, Dim::VOLTAGE, "V")],
                note: format!(
                    "The true rm is {} ohm/m. The current must be within {}% of the rated one. The pass pins the player's own rm = V / (i0 b).",
                    l.rm,
                    BAR_TOLERANCE * 100.0
                ),
                placed: Inputs::new(),
            }
        }
        PuzzleKind::HarbourLamp => {
            let length = l.lamp_length_needed();
            Solution {
                steps: vec![
                    format!("The lamp's rated current is I = PL / VL = {} / {} = {} A.", l.lamp_watts, l.lamp_volts, s(l.lamp_amps())),
                    format!(
                        "Bar and lamp are in series: the same current goes through both and their voltages add to Vs. The bar takes Vs - VL = {} V.",
                        s(l.held - l.lamp_volts)
                    ),
                    format!(
                        "Its resistance must be (Vs - VL) / I = {} ohm, so x = (Vs - VL) / (I rm) = {} m.",
                        s((l.held - l.lamp_volts) / l.lamp_amps()),
                        s(length)
                    ),
                ],
                answers: vec![answer("length", "Bar in the path", length, Dim::LENGTH, "m")],
                note: format!(
                    "The lamp is a plain resistance of {} ohm. Its current must be within {}% of the rating.",
                    s(l.lamp_ohms()),
                    LAMP_TOLERANCE * 100.0
                ),
                placed: Inputs::new(),
            }
        }
        PuzzleKind::Break => {
            let runs = l.fewest_runs();
            let one = l.run_ohms();
            let needed = l.near_volts_needed(runs);
            let others: Vec<String> = (runs + 1..=MOST_RUNS).map(|n| format!("{n} runs need {} V", s(l.near_volts_needed(n)))).collect();
            Solution {
                steps: vec![
                    format!(
                        "The current goes out through one core and back through the other, so one run is 2 L = {} m of copper: R = rho 2 L / A = {} ohm.",
                        2 * l.gap,
                        s(one)
                    ),
                    format!(
                        "n runs side by side have n times the copper, so R / n. The near post must give V = Vn + In R / n, with Vn = {} V and In = {} A.",
                        l.far_volts, l.far_amps
                    ),
                    format!(
                        "The top is {} V. {} run{} would need {} V, which is too much; {runs} need {} V.",
                        s(l.post_top),
                        runs - 1,
                        plural(runs - 1),
                        s(l.near_volts_needed(runs - 1)),
                        s(needed)
                    ),
                ],
                answers: vec![answer("runs", "Runs of cable", runs as f64, Dim::NONE, ""), answer("voltage", "Near post voltage", needed, Dim::VOLTAGE, "V")],
                note: format!("More runs work too: {}. The far post must get its voltage within {}%.", others.join(", "), BREAK_TOLERANCE * 100.0),
                placed: Inputs::new(),
            }
        }
        PuzzleKind::Cells => {
            let (i2, i4) = (l.tray_amps(2), l.tray_amps(4));
            let (v2, v4) = (l.cells_volts_at(i2), l.cells_volts_at(i4));
            Solution {
                steps: vec![
                    format!("With the tray empty nothing is drawn, and the meter reads the emf outright: {} V.", s(metered(l.emf))),
                    format!(
                        "With two blocks in the tray it reads {} V and {} A. V = emf - I rc, so rc = (emf - V) / I = {} ohm.",
                        s(metered(v2)),
                        s(metered(i2)),
                        s((metered(l.emf) - metered(v2)) / metered(i2))
                    ),
                    format!(
                        "Or from two loads: with four blocks it reads {} V and {} A, and rc = (V4 - V2) / (I2 - I4). Then emf = V + I rc.",
                        s(metered(v4)),
                        s(metered(i4))
                    ),
                ],
                answers: vec![
                    answer("emf", "Voltage with nothing drawing", l.emf, Dim::VOLTAGE, "V"),
                    answer("rc", "The cells' own resistance", l.rc, Dim::RESISTANCE, "ohm"),
                ],
                note: format!(
                    "The test draws {} A and {} A and compares emf - I rc from the player's numbers with the real voltage, within {}% each time.",
                    CELL_LOADS[0],
                    CELL_LOADS[1],
                    CELLS_TOLERANCE * 100.0
                ),
                placed: placed_inputs(kind, 0),
            }
        }
        PuzzleKind::Stand => {
            let (length, fuse) = (l.stand_length_needed(), l.stand_fuse());
            let stand = Stand { bars: LADDER, fuse: FUSES.iter().position(|f| *f == fuse) };
            let mut placed = placed_inputs(kind, stand.to_saved());
            placed.remove("fuse");
            Solution {
                steps: vec![
                    "All three lamps have the same rated voltage, so they go side by side: each lamp's left contact to the supply rail, each right contact to the \
                     return rail. In a row they would share the voltage."
                        .into(),
                    format!("Side by side the currents add: I = (P1 + P2 + P3) / VL = {} A.", s(l.stand_amps())),
                    format!(
                        "Round the loop, emf = I (rc + rm x) + VL, so x = ((emf - VL) / I - rc) / rm = (({} - {}) / {} - {}) / {} = {} m.",
                        l.emf,
                        l.stand_volts,
                        s(l.stand_amps()),
                        l.rc,
                        l.rm,
                        s(length)
                    ),
                    format!("With the lamps bridged only rc and the bar limit the current: emf / (rc + rm x) = {} A.", s(l.bridged_amps(length))),
                    format!("The fuse must hold at {} A and blow at {} A: the {fuse} A one.", s(l.stand_amps()), s(l.bridged_amps(length))),
                ],
                answers: vec![answer("fuse", "Fuse", fuse as f64, Dim::CURRENT, "A"), answer("length", "Bar in the path", length, Dim::LENGTH, "m")],
                note: format!(
                    "Every lamp's current must be within {}% of its rating. Joining the bow lamp the other way round, with a bar from each neighbour, is the same circuit \
                     and passes too.",
                    STAND_TOLERANCE * 100.0
                ),
                placed,
            }
        }
        _ => unreachable!("{NOT_THIS_CHAPTER}"),
    }
}

/// What the player's own values teach about this world: the constants a pass pins in the notebook, as
/// name, label and value.
pub(crate) fn learned(kind: PuzzleKind, l: &Ch2Layout, inputs: &Inputs) -> Vec<(&'static str, &'static str, Quantity)> {
    let value = |key: &str| inputs[key].value;
    match kind {
        PuzzleKind::LongBar => {
            vec![("rm", "resistance of one metre of dark stone", Quantity::new(value("voltage") / (l.bar_amps * l.bar as f64), Dim::RESISTANCE_PER_LENGTH))]
        }
        PuzzleKind::Cells => vec![
            ("emf", "voltage of the cells with nothing drawing on them", Quantity::new(value("emf"), Dim::VOLTAGE)),
            ("rc", "the cells' own resistance", Quantity::new(value("rc"), Dim::RESISTANCE)),
        ],
        _ => Vec::new(),
    }
}

pub(crate) fn demo(kind: PuzzleKind, l: &Ch2Layout, placed: u32) -> Option<DemoPlayback> {
    let step = |scene, seconds, amps, volts, lamps| DemoStep { scene, seconds, amps, volts, lamps };
    let steps = match kind {
        PuzzleKind::LongBar => {
            let amps = |volts: f64, metres: u32| volts / (l.rm * metres as f64);
            let (a, v) = (l.sample, l.idle);
            [(v, a), (2.0 * v, a), (2.0 * v, 2 * a)]
                .map(|(volts, metres)| step(DemoScene::Sample { metres }, 3.0, amps(volts, metres), volts, [0.0; 2]))
                .to_vec()
        }
        PuzzleKind::HarbourLamp => {
            // Brightness as a share of the rated power. It stops half way to the answer, still dim.
            let at = |metres: f64| {
                let amps = l.lamp_amps_at(metres);
                (amps, [(amps / l.lamp_amps()).powi(2), 0.0])
            };
            let (amps, lamps) = at(LAMP_SLIDE as f64);
            let mut steps: Vec<DemoStep> = (0..3).map(|place| step(DemoScene::Clipped { place }, 2.0, amps, l.held, lamps)).collect();
            let metres = (LAMP_SLIDE as f64 + l.lamp_length_needed()) / 2.0;
            let (amps, lamps) = at(metres);
            steps.push(step(DemoScene::Slide { metres }, 4.0, amps, l.held, lamps));
            steps
        }
        PuzzleKind::Break => {
            // A small lamp of its own on a steady supply: the figures are the same in every save.
            let at = |ohms: f64| {
                let mut c = Circuit::new(3);
                c.supply(0, 1, 12.0, 0.0);
                c.resistor(1, 2, ohms);
                let lamp = c.resistor(2, 0, 3.0);
                let amps = c.solve().expect("the lamp limits the current").amps(lamp);
                (amps, [(amps / 4.0).powi(2), 0.0])
            };
            [(false, 1, 0.1), (true, 1, 2.0), (true, 2, 1.0)]
                .map(|(long, runs, ohms)| {
                    let (amps, lamps) = at(ohms);
                    step(DemoScene::Cable { long, runs }, 3.0, amps, 12.0, lamps)
                })
                .to_vec()
        }
        PuzzleKind::Cells => {
            if !Cradle::from_saved(placed).pack {
                return None;
            }
            // Lamps of the cradle's own. No current is shown, so nothing about the pack can be worked out.
            let lamp = 3.5;
            let at = |n: usize| {
                let amps = if n == 0 { 0.0 } else { l.emf / (l.rc + lamp / n as f64) };
                let volts = l.cells_volts_at(amps);
                let share = (volts / l.emf).powi(2);
                (amps, volts, std::array::from_fn(|i| if i < n { share } else { 0.0 }))
            };
            (0..3)
                .map(|n| {
                    let (amps, volts, lamps) = at(n);
                    step(DemoScene::OnCells { lamps: n }, if n == 0 { 1.5 } else { 3.0 }, amps, volts, lamps)
                })
                .collect()
        }
        PuzzleKind::Stand => {
            // Two equal lamps on a supply at their rated voltage: a quarter of the power each in a row.
            let one = l.side_watts / l.stand_volts;
            vec![
                step(DemoScene::InARow, 3.0, one / 2.0, l.stand_volts, [0.25; 2]),
                step(DemoScene::SideBySide, 3.0, 2.0 * one, l.stand_volts, [1.0; 2]),
                step(DemoScene::Bridged, 2.0, 0.0, l.stand_volts, [0.0; 2]),
            ]
        }
        _ => unreachable!("{NOT_THIS_CHAPTER}"),
    };
    Some(DemoPlayback::Circuit { steps })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::puzzle::{InputError, Instance};

    const SEEDS: u64 = 1000;
    const KINDS: [PuzzleKind; 5] = [PuzzleKind::LongBar, PuzzleKind::HarbourLamp, PuzzleKind::Break, PuzzleKind::Cells, PuzzleKind::Stand];

    fn q(value: f64, dim: Dim) -> Quantity {
        Quantity::new(value, dim)
    }

    fn inputs(pairs: &[(&str, f64, Dim)]) -> Inputs {
        pairs.iter().map(|(k, v, d)| (k.to_string(), q(*v, *d))).collect()
    }

    fn stand_inputs(bars: u32, fuse: Option<usize>, length: f64) -> Inputs {
        let mut inputs = placed_inputs(PuzzleKind::Stand, Stand { bars, fuse }.to_saved());
        inputs.insert("length".into(), Quantity::metres(length));
        inputs
    }

    #[test]
    fn the_numbers_are_the_seeds_and_in_range() {
        assert_eq!(Ch2Layout::generate(7), Ch2Layout::generate(7));
        assert_ne!(Ch2Layout::generate(7), Ch2Layout::generate(8));
        for seed in 0..SEEDS {
            let l = Ch2Layout::generate(seed);
            assert!((0.30..=0.80).contains(&l.rm), "seed {seed}: rm {}", l.rm);
            assert!((2..=3).contains(&l.sample) && (5..=8).contains(&l.bar) && l.sample < l.bar);
            assert!((10.0..=45.0).contains(&l.bar_volts_needed()), "seed {seed}");
            assert!((5.0..=21.0).contains(&l.lamp_length_needed()) && l.lamp_length_needed() < LAMP_SLIDE as f64);
            assert!((24..=34).contains(&l.gap));
            assert!((0.32..=0.78).contains(&l.run_ohms()), "seed {seed}: {}", l.run_ohms());
            assert!((2..=3).contains(&l.fewest_runs()), "seed {seed}");
            assert!((1.0..=6.5).contains(&l.stand_length_needed()));
            assert!((6.0..=17.5).contains(&l.stand_amps()), "seed {seed}: {}", l.stand_amps());
            assert!([10, 20].contains(&l.stand_fuse()), "seed {seed}: {}", l.stand_fuse());
            // The cells keep some voltage at the larger load of their test.
            assert!(l.cells_volts_at(CELL_LOADS[1]) > 5.0, "seed {seed}");
        }
    }

    #[test]
    fn every_puzzle_is_solvable_and_a_tenth_out_fails() {
        for seed in 0..SEEDS {
            let l = Ch2Layout::generate(seed);
            for kind in KINDS {
                let puzzle = Instance::new(kind, &l);
                let outcome = puzzle.evaluate(&puzzle.solution().inputs()).unwrap();
                assert!(outcome.pass, "seed {seed} {kind:?}: {} {}", outcome.headline, outcome.detail);
                assert!(!outcome.comparisons.is_empty());
                for spec in puzzle.inputs().iter().filter(|s| s.source == InputSource::Typed) {
                    for factor in [0.9, 1.1] {
                        let mut wrong = puzzle.solution().inputs();
                        wrong.get_mut(spec.key).unwrap().value *= factor;
                        match puzzle.evaluate(&wrong) {
                            Ok(outcome) => {
                                // A tenth on the cells' resistance moves the voltage at the large load by
                                // at least 0.7 V, and a tenth on the stand's bar moves its current by less
                                // than the tolerance when the bar is short.
                                let short = kind == PuzzleKind::Stand && l.stand_length_needed() < 4.0;
                                assert!(!outcome.pass || short, "seed {seed} {kind:?} {} x{factor} passed", spec.key);
                                if !outcome.pass {
                                    assert!(outcome.comparisons.is_empty(), "a miss says which way, not how far");
                                }
                            }
                            Err(InputError::OutOfRange { .. }) => {}
                            Err(other) => panic!("seed {seed} {kind:?}: {other}"),
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_miss_never_quotes_a_reading() {
        for seed in 0..200 {
            let l = Ch2Layout::generate(seed);
            for kind in KINDS {
                let puzzle = Instance::new(kind, &l);
                for factor in [0.5, 0.8, 1.3] {
                    let mut wrong = puzzle.solution().inputs();
                    for spec in puzzle.inputs().iter().filter(|s| s.source == InputSource::Typed) {
                        wrong.get_mut(spec.key).unwrap().value *= factor;
                    }
                    let Ok(outcome) = puzzle.evaluate(&wrong) else { continue };
                    if outcome.pass {
                        continue;
                    }
                    // The loads of the cradle's test are the only figures in any of them.
                    let text = outcome.detail.replace("With 4 A", "").replace("With 18 A", "");
                    assert!(!text.contains(|c: char| c.is_ascii_digit()), "{kind:?}: {text}");
                }
            }
        }
    }

    #[test]
    fn the_common_wrong_methods_fail() {
        for seed in 0..SEEDS {
            let l = Ch2Layout::generate(seed);
            // The harbour lamp, as if the lamp weren't there.
            let forgot_lamp = l.held / l.lamp_amps() / l.rm;
            let share = l.lamp_amps_at(forgot_lamp) / l.lamp_amps();
            assert!(share < 0.801, "seed {seed}: {share}");
            // The break, without the way back.
            for runs in l.fewest_runs()..=MOST_RUNS {
                let volts = l.far_volts + l.far_amps * l.run_ohms() / runs as f64 / 2.0;
                assert!(l.far_volts_at(runs, volts) / l.far_volts < 0.98, "seed {seed}, {runs} runs");
            }
            // The stand, without the cells' own resistance.
            let length = (l.emf - l.stand_volts) / l.stand_amps() / l.rm;
            let (_, shares) = l.stand_solved(LADDER, length);
            assert!(shares[BOW] < 0.93, "seed {seed}: {}", shares[BOW]);
        }
    }

    /// Readings as the player takes them: the meter to hundredths, the ruler exact.
    fn own_rm(l: &Ch2Layout) -> f64 {
        let amps = l.meter_amps(Conductor::Sample, Cradle::default()).value;
        let volts = l.meter_volts(Contact::Sample(true), Contact::Sample(false), Cradle::default()).unwrap().value;
        volts / amps / l.sample as f64
    }

    #[test]
    fn the_players_own_readings_are_good_enough_all_the_way() {
        for seed in 0..SEEDS {
            let l = Ch2Layout::generate(seed);
            let rm = own_rm(&l);
            assert!((rm / l.rm - 1.0).abs() < 0.007, "seed {seed}: rm {rm} for {}", l.rm);
            let bar = Instance::new(PuzzleKind::LongBar, &l);
            let entered = inputs(&[("voltage", l.bar_amps * rm * l.bar as f64, Dim::VOLTAGE)]);
            assert!(bar.evaluate(&entered).unwrap().pass, "seed {seed}");
            // What the pass pins is the player's own rm.
            let learned = bar.learned(&entered);
            assert_eq!(learned[0].0, "rm");
            assert_eq!(learned[0].2.dim.unit_symbol(), "ohm/m");
            assert!((learned[0].2.value - rm).abs() < 1e-9);

            // The harbour lamp, with an rm as far out as the first pass allows.
            for rm in [rm, l.rm * (1.0 + BAR_TOLERANCE), l.rm * (1.0 - BAR_TOLERANCE)] {
                let held = l.meter_volts(Contact::Held(false), Contact::Held(true), Cradle::default()).unwrap().value;
                let length = (held - l.lamp_volts) / (l.lamp_amps() * rm);
                let lamp = Instance::new(PuzzleKind::HarbourLamp, &l);
                assert!(lamp.evaluate(&inputs(&[("length", length, Dim::LENGTH)])).unwrap().pass, "seed {seed}: rm {rm}");
            }

            // The cells, from the empty tray and any one load, or from two loads.
            let at = |blocks| {
                let cradle = Cradle { blocks, pack: true };
                (l.meter_volts(Contact::Pack(true), Contact::Pack(false), cradle).unwrap().value, l.meter_amps(Conductor::Tray, cradle).value)
            };
            let cells = Instance::new(PuzzleKind::Cells, &l);
            let emf = at(0).0;
            assert_eq!(at(0).1, 0.0);
            for blocks in 1..=MOST_TRAY {
                let (v, i) = at(blocks);
                let entered = inputs(&[("emf", emf, Dim::VOLTAGE), ("rc", (emf - v) / i, Dim::RESISTANCE)]);
                assert!(cells.evaluate(&entered).unwrap().pass, "seed {seed}: {blocks} blocks");
            }
            let ((v1, i1), (v4, i4)) = (at(1), at(4));
            let rc = (v4 - v1) / (i1 - i4);
            let entered = inputs(&[("emf", v4 + i4 * rc, Dim::VOLTAGE), ("rc", rc, Dim::RESISTANCE)]);
            assert!(cells.evaluate(&entered).unwrap().pass, "seed {seed}: two loads");
            assert_eq!(cells.learned(&entered).iter().map(|(n, ..)| *n).collect::<Vec<_>>(), ["emf", "rc"]);

            // The stand, with every earlier constant as far out as its pass allows.
            let stand = Instance::new(PuzzleKind::Stand, &l);
            let fuse = FUSES.iter().position(|f| *f == l.stand_fuse());
            for rm in [l.rm * (1.0 - BAR_TOLERANCE), l.rm * (1.0 + BAR_TOLERANCE)] {
                for (small, large) in [(0.99, 0.99), (0.99, 1.01), (1.01, 0.99), (1.01, 1.01)] {
                    // The corners of what the cradle passes: 1 % out at each load, either way.
                    let (v4, v18) = (l.cells_volts_at(CELL_LOADS[0]) * small, l.cells_volts_at(CELL_LOADS[1]) * large);
                    let rc = (v4 - v18) / (CELL_LOADS[1] - CELL_LOADS[0]);
                    let emf = v4 + CELL_LOADS[0] * rc;
                    let length = ((emf - l.stand_volts) / l.stand_amps() - rc) / rm;
                    let outcome = stand.evaluate(&stand_inputs(LADDER, fuse, length)).unwrap();
                    assert!(outcome.pass, "seed {seed}: {} {}", outcome.headline, outcome.detail);
                }
            }
        }
    }

    /// Tests a player needs who halves a range on the side each miss points to.
    fn halving(mut low: f64, mut high: f64, mut miss: impl FnMut(f64) -> Option<bool>) -> u32 {
        for tests in 1..=60 {
            let middle = (low + high) / 2.0;
            match miss(middle) {
                None => return tests,
                Some(true) => high = middle,
                Some(false) => low = middle,
            }
        }
        60
    }

    fn check_guessing(what: &str, mean_at_least: f64, lucky_at_most: f64, tests: impl Fn(&Ch2Layout) -> u32) {
        let tests: Vec<u32> = (0..SEEDS).map(|seed| tests(&Ch2Layout::generate(seed))).collect();
        let mean = tests.iter().sum::<u32>() as f64 / tests.len() as f64;
        let lucky = tests.iter().filter(|t| **t <= 3).count() as f64 / tests.len() as f64;
        println!("guessing at {what}: {mean:.2} tests on average, {:.0}% within three", lucky * 100.0);
        assert!(mean >= mean_at_least, "{what}: a guesser needs only {mean:.2} tests on average");
        assert!(lucky <= lucky_at_most, "{what}: a guesser is done within three tests {:.0}% of the time", lucky * 100.0);
    }

    #[test]
    fn guessing_at_the_long_bar_takes_more_tests_than_a_station_has_charges() {
        check_guessing("the long bar", 5.0, 0.15, |l| {
            let bar = Instance::new(PuzzleKind::LongBar, l);
            halving(0.0, PILE_TOP, |v| {
                let outcome = bar.evaluate(&inputs(&[("voltage", v, Dim::VOLTAGE)])).unwrap();
                (!outcome.pass).then_some(outcome.headline == "The pile let go")
            })
        });
    }

    #[test]
    fn guessing_at_the_harbour_lamp_takes_more_tests_than_a_station_has_charges() {
        check_guessing("the harbour lamp", 4.5, 0.20, |l| {
            let lamp = Instance::new(PuzzleKind::HarbourLamp, l);
            halving(0.0, LAMP_SLIDE as f64, |x| {
                let outcome = lamp.evaluate(&inputs(&[("length", x, Dim::LENGTH)])).unwrap();
                // Too dim means too much bar.
                (!outcome.pass).then_some(outcome.headline == "Too dim")
            })
        });
    }

    #[test]
    fn guessing_at_the_break_takes_more_tests_than_a_station_has_charges() {
        check_guessing("the break", 6.0, 0.05, |l| {
            let station = Instance::new(PuzzleKind::Break, l);
            let (mut runs, mut low, mut high) = (2, 0.0, l.post_top);
            for tests in 1..=60 {
                let v = (low + high) / 2.0;
                let outcome = station.evaluate(&inputs(&[("runs", runs as f64, Dim::NONE), ("voltage", v, Dim::VOLTAGE)])).unwrap();
                if outcome.pass {
                    return tests;
                }
                if outcome.headline == "The light died on the way" {
                    low = v
                } else {
                    high = v
                }
                if (high - low) / high < 0.02 {
                    runs = (runs + 1).min(MOST_RUNS);
                    (low, high) = (0.0, l.post_top);
                }
            }
            60
        });
    }

    #[test]
    fn guessing_at_the_cells_takes_more_tests_than_a_station_has_charges() {
        // The meter gives the emf outright, so only the resistance is guessed.
        check_guessing("the cells' resistance", 5.5, 0.08, |l| {
            let cells = Instance::new(PuzzleKind::Cells, l);
            halving(0.0, 3.0, |rc| {
                let outcome = cells.evaluate(&inputs(&[("emf", metered(l.emf), Dim::VOLTAGE), ("rc", rc, Dim::RESISTANCE)])).unwrap();
                (!outcome.pass).then_some(outcome.detail.contains("above"))
            })
        });
    }

    #[test]
    fn guessing_at_the_stand_takes_more_tests_than_a_station_has_charges() {
        // With the wiring right from the start, which is itself the larger half of the job.
        check_guessing("the stand", 4.2, 0.25, |l| {
            let stand = Instance::new(PuzzleKind::Stand, l);
            let (mut low, mut high, mut fuse) = (0.0, STAND_SLIDE as f64, 1);
            for tests in 1..=60 {
                let length = (low + high) / 2.0;
                let outcome = stand.evaluate(&stand_inputs(LADDER, Some(fuse), length)).unwrap();
                let Playback::Light(LightTest::Stand { end, .. }) = outcome.playback else { panic!("the stand's test") };
                match end {
                    StandEnd::Passed => return tests,
                    StandEnd::BlewAtOnce if fuse < 2 => fuse += 1,
                    StandEnd::BlewAtOnce => low = length,
                    StandEnd::HeldWhenBridged => fuse -= 1,
                    StandEnd::LampsWrong if outcome.detail.contains("bright") => low = length,
                    StandEnd::LampsWrong => high = length,
                }
            }
            60
        });
    }

    #[test]
    fn only_a_ladder_lights_the_stand() {
        // Every way to lay up to six bars, each over the whole slide: two work, the ladder and the
        // same circuit with the bow lamp joined the other way round.
        let turned = 1 << 0 | 1 << 2 | 1 << 3 | 1 << 5 | 1 << 6 | 1 << 7;
        let layouts: Vec<u32> = (0..256u32).filter(|bars| bars.count_ones() <= COPPER_BARS).collect();
        assert_eq!(layouts.len(), 247);
        for seed in 0..12 {
            let l = Ch2Layout::generate(seed);
            let lengths: Vec<f64> = (0..=48).map(|i| i as f64 * 0.25).chain([l.stand_length_needed()]).collect();
            let working: Vec<u32> = layouts
                .iter()
                .copied()
                .filter(|bars| lengths.iter().any(|x| l.stand_solved(*bars, *x).1.iter().all(|s| (s - 1.0).abs() <= STAND_TOLERANCE)))
                .collect();
            assert_eq!(working, [LADDER, turned], "seed {seed}");
            // Three in a row: the current through the bow lamp never comes near its rating.
            let row = 1 << 0 | 1 << 6 | 1 << 7 | 1 << 5;
            assert!(l.stand_solved(row, 0.0).1[BOW] < 0.7, "seed {seed}");
        }
    }

    #[test]
    fn the_stand_says_what_happened_first() {
        let l = Ch2Layout::generate(4);
        let stand = Instance::new(PuzzleKind::Stand, &l);
        let right = l.stand_length_needed();
        let run = |bars, fuse, length| stand.evaluate(&stand_inputs(bars, Some(fuse), length)).unwrap();
        assert_eq!(run(LADDER, 0, right).headline, "The fuse blew");
        assert_eq!(run(LADDER, 3, right).headline, "The fuse held");
        let dim = run(LADDER, 3, 12.0);
        assert_eq!(dim.detail, "All three lamps were too dim.");
        // One side lamp left out.
        let two = run(LADDER & !1, 3, right);
        assert!(two.detail.ends_with("the left side lamp stayed dark, and the right side lamp burned too bright."), "{}", two.detail);
        // A bar straight from rail to rail, through two contacts of one lamp: a short circuit.
        assert_eq!(run(1 << 1 | 1 << 6 | 1 << 3, 1, 0.0).headline, "The fuse blew");
    }

    #[test]
    fn stations_say_what_is_missing() {
        let l = Ch2Layout::generate(1);
        let of = |kind| Instance::new(kind, &l);
        assert!(of(PuzzleKind::Break).unready(0).unwrap().starts_with("Lay a run of cable first"));
        assert_eq!(of(PuzzleKind::Break).unready(1), None);
        let cells = of(PuzzleKind::Cells);
        assert!(cells.unready(Cradle { blocks: 2, pack: false }.to_saved()).unwrap().starts_with("The cradle is empty"));
        assert!(cells.demo_unready(0).is_some() && cells.demo_raised(0).is_none());
        let ready = Cradle { blocks: 0, pack: true }.to_saved();
        assert!(cells.unready(ready).is_none() && cells.demo_unready(ready).is_none() && cells.demo_raised(ready).is_some());
        let stand = of(PuzzleKind::Stand);
        assert!(stand.unready(0).unwrap().contains("no way from one rail to the other"));
        assert!(stand.unready(Stand { bars: LADDER, fuse: None }.to_saved()).unwrap().contains("no fuse"));
        assert!(stand.unready(Stand { bars: 0b0111, fuse: Some(1) }.to_saved()).is_some(), "one rail only");
        assert_eq!(stand.unready(Stand { bars: LADDER, fuse: Some(1) }.to_saved()), None);
        assert_eq!(
            stand.built(Stand { bars: 0b10, fuse: Some(1) }.to_saved()).unwrap(),
            "the 10 A fuse in the holder; copper bars laid: supply rail to bow lamp"
        );

        let refused = |kind, pairs: &[(&str, f64, Dim)]| of(kind).evaluate(&inputs(pairs)).unwrap_err().to_string();
        assert_eq!(refused(PuzzleKind::LongBar, &[("voltage", 61.0, Dim::VOLTAGE)]), "Pile voltage: the pile goes no higher than 60 V.");
        assert!(refused(PuzzleKind::LongBar, &[("voltage", 6.0, Dim::CURRENT)]).contains("needs to be a voltage (V)"));
        assert!(refused(PuzzleKind::HarbourLamp, &[("length", 24.5, Dim::LENGTH)]).contains("the bar is 24 m long"));
        let over = [("runs", 2.0, Dim::NONE), ("voltage", l.post_top + 0.1, Dim::VOLTAGE)];
        assert!(refused(PuzzleKind::Break, &over).contains("the near post goes no higher than"));
        assert!(refused(PuzzleKind::Cells, &[("emf", 24.0, Dim::VOLTAGE), ("rc", -1.0, Dim::RESISTANCE)]).contains("less than zero"));
    }

    #[test]
    fn what_is_placed_survives_the_save() {
        for blocks in 0..=MOST_TRAY {
            for pack in [false, true] {
                let cradle = Cradle { blocks, pack };
                assert_eq!(Cradle::from_saved(cradle.to_saved()), cradle);
            }
        }
        for bars in (0..256u32).filter(|b| b.count_ones() <= COPPER_BARS) {
            for fuse in [None, Some(0), Some(1), Some(2), Some(3)] {
                let stand = Stand { bars, fuse };
                assert_eq!(Stand::from_saved(stand.to_saved()), stand);
            }
        }
        assert_eq!(Stand::from_saved(0xFF).bars.count_ones(), COPPER_BARS);
    }

    #[test]
    fn the_meter_reads_only_what_the_puzzles_name() {
        let l = Ch2Layout::generate(3);
        let none = Cradle::default();
        assert_eq!(l.meter_volts(Contact::Sample(false), Contact::Sample(true), none).unwrap().value, l.idle);
        assert_eq!(l.meter_volts(Contact::Sample(false), Contact::Sample(false), none).unwrap().value, 0.0);
        assert_eq!(l.meter_volts(Contact::Sample(false), Contact::Held(true), none), None);
        assert_eq!(l.meter_volts(Contact::Pack(false), Contact::Pack(true), none), None);
        let loaded = Cradle { blocks: 1, pack: true };
        let (v, i) = (l.meter_volts(Contact::Pack(false), Contact::Pack(true), loaded).unwrap(), l.meter_amps(Conductor::Tray, loaded));
        assert!(v.value < l.emf && i.value > 10.0 && i.value <= 45.0);
        assert!((v.value / i.value - l.rm).abs() < 0.001, "one block is one metre of bar");
    }

    #[test]
    fn demonstrations_show_the_idea_and_give_nothing_away() {
        for seed in 0..SEEDS {
            let l = Ch2Layout::generate(seed);
            let steps = |kind, placed| {
                let demo = Instance::new(kind, &l).demo_raised(placed).unwrap();
                assert!((5.0..15.0).contains(&demo.duration()), "{kind:?}: {} s", demo.duration());
                let DemoPlayback::Circuit { steps } = demo else { panic!("a circuit") };
                steps
            };
            let bar = steps(PuzzleKind::LongBar, 0);
            assert!((bar[1].amps / bar[0].amps - 2.0).abs() < 1e-9 && (bar[2].amps / bar[1].amps - 0.5).abs() < 1e-9);

            let lamp = steps(PuzzleKind::HarbourLamp, 0);
            assert!(lamp[..3].windows(2).all(|w| w[0].amps == w[1].amps), "the same current everywhere");
            assert!(lamp[3].lamps[0] > lamp[2].lamps[0] && lamp[3].lamps[0] < 0.95, "seed {seed}: brighter, and still short of its rating");

            let cable = steps(PuzzleKind::Break, 0);
            assert!(cable[1].lamps[0] < 0.6 * cable[0].lamps[0] && cable[2].lamps[0] > cable[1].lamps[0] && cable[2].lamps[0] < cable[0].lamps[0]);

            let cells = steps(PuzzleKind::Cells, Cradle { blocks: 0, pack: true }.to_saved());
            assert!(cells[0].volts > cells[1].volts && cells[1].volts > cells[2].volts && cells[2].lamps[0] < cells[1].lamps[0]);

            let stand = steps(PuzzleKind::Stand, 0);
            assert!(stand[1].lamps[0] > stand[0].lamps[0]);
        }
    }

    #[test]
    fn tests_last_as_long_as_they_show_something() {
        let l = Ch2Layout::generate(2);
        for kind in KINDS {
            let puzzle = Instance::new(kind, &l);
            let Playback::Light(test) = puzzle.evaluate(&puzzle.solution().inputs()).unwrap().playback else { panic!("a circuit") };
            assert!((2.0..9.0).contains(&test.duration()), "{kind:?}: {}", test.duration());
        }
    }
}
