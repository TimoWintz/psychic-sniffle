//! The snapshot handed to the tutor: a plain copy of what it is allowed to know.
//!
//! This is the only thing that crosses from the game to the tutor. It is data; it holds no handle to
//! anything in the game.

use physics_core::content::{Chapter, PuzzleDef};
use physics_core::first_light::{CELL_LOADS, Ch2Layout, FUSES, MOST_RUNS, PILE_TOP, is_light};
use physics_core::materials::Material;
use physics_core::progress::Save;
use physics_core::puzzle::{InputSource, Instance, PuzzleKind};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ConceptCard {
    pub title: String,
    pub card: String,
    /// Optional derivation shown collapsed in the handbook.
    pub derivation: Option<String>,
    /// Whether the page is in the player's handbook yet (pages are found by watching experiments).
    pub found: bool,
    /// Where the player can find the page while it is locked.
    pub hint: String,
}

/// The station's free experiment, and what the player made of it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ExperimentLine {
    pub question: String,
    pub choices: Vec<String>,
    /// What actually happens.
    pub answer: String,
    pub watched: bool,
    /// The choice made before the first run, if any.
    pub guess: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AskedValue {
    pub label: String,
    /// "a speed (m/s)"
    pub dimension: String,
    /// What the player has typed in the blueprint so far, if anything.
    pub draft: String,
    /// For a value the player sets by building in the world rather than typing: what stands there
    /// now ("2 blocks in the jack frame").
    pub built: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NotebookLine {
    pub name: String,
    pub label: String,
    pub value: String,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AttemptLine {
    pub committed: Vec<String>,
    pub pass: bool,
    pub headline: String,
    pub detail: String,
}

/// A numeric value the tutor must not reveal, as a range of numbers in one unit.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Secret {
    pub low: f64,
    pub high: f64,
    /// If non-empty, a number only counts when one of these words follows it ("deg", "m/s"). Used for
    /// wide ranges, where redacting every number inside would catch innocent ones. A word counts only
    /// as a whole word: "m" is not the start of "m/s" or "metres".
    pub only_before: Vec<String>,
    /// How many other words may stand between the number and the word that scopes it, for counting
    /// nouns ("5 stone blocks", "5 of the blocks").
    pub gap: usize,
    /// For an answer measured rather than counted: a whole number in the reply counts only with one of
    /// these units after it ("about 12 m/s"). The 2 in "(1/2) g t^2" or "3 charges" is left alone, even
    /// when the answer is close to 2 or 3.
    pub whole_needs: Vec<String>,
}

impl Secret {
    /// Every number from `low` to `high`, wherever it stands.
    pub fn between(low: f64, high: f64) -> Self {
        Secret { low: low.min(high), high: low.max(high), only_before: Vec::new(), gap: 0, whole_needs: Vec::new() }
    }

    /// A value and everything within [`SECRET_MARGIN`] of it. With `whole_needs`, a whole number in
    /// the reply counts only with one of those units after it; leave it empty for a value that is a
    /// count or a length in whole metres, which is guarded wherever it stands.
    pub fn near(value: f64, whole_needs: &[&str]) -> Self {
        let secret = Secret::between(value * (1.0 - SECRET_MARGIN), value * (1.0 + SECRET_MARGIN));
        Secret { whole_needs: words(whole_needs), ..secret }
    }

    /// Only where one of `words` follows the number.
    pub fn before(self, words_after: &[&str]) -> Self {
        Secret { only_before: words(words_after), ..self }
    }

    /// Allow `gap` words between the number and the word that scopes it.
    pub fn gap(self, gap: usize) -> Self {
        Secret { gap, ..self }
    }
}

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| w.to_string()).collect()
}

/// How a unit is written after a number, by the unit's symbol in the puzzle ("m/s", "deg").
pub fn spellings(unit: &str) -> &'static [&'static str] {
    match unit {
        "m" => &["m", "metre", "metres", "meter", "meters"],
        "m/s" => SPEED_WORDS,
        // "m/s" covers "m/s^2" and "m/s²" too.
        "m/s^2" => &["m/s", "m s", "metres per second", "meters per second"],
        "deg" => ANGLE_WORDS,
        "" | "rad" => &["rad", "radian", "radians"],
        "V" => VOLT_WORDS,
        "A" => AMP_WORDS,
        "ohm" => &["ohm", "ohms", "Ω"],
        "ohm/m" => &["ohm/m", "ohms/m", "Ω/m", "ohm per metre", "ohms per metre", "ohm per meter", "ohms per meter", "Ω per metre"],
        _ => &[],
    }
}

const SPEED_WORDS: &[&str] = &["m/s", "m s", "metres per second", "meters per second", "metre per second", "meter per second"];
const ANGLE_WORDS: &[&str] = &["deg", "degree", "degrees", "°", "º"];
const LENGTH_WORDS: &[&str] = &["m", "metre", "metres", "meter", "meters"];
const VOLT_WORDS: &[&str] = &["V", "volt", "volts"];
const AMP_WORDS: &[&str] = &["A", "amp", "amps", "ampere", "amperes"];
const COUNTED_RUNS: &[&str] = &["run", "runs", "cable", "cables", "length", "lengths", "strand", "strands"];
const COUNTED_BLOCKS: &[&str] = &["block", "blocks", "crate", "crates", "box", "boxes"];

/// What to guard at one of chapter 1.2's stations. Its lengths run to a fraction of a metre, so a bare
/// whole number isn't one of them.
fn light_secrets(kind: PuzzleKind, l: &Ch2Layout) -> Vec<Secret> {
    let measured = |value: f64, unit: &str| Secret::near(value, spellings(unit));
    let counted = |n: u32| Secret::between(n as f64 - 0.01, n as f64 + 0.01);
    match kind {
        // The dark stone's resistance per metre is the whole of the puzzle but for one multiplication.
        PuzzleKind::LongBar => vec![measured(l.bar_volts_needed(), "V"), measured(l.rm, "ohm/m")],
        PuzzleKind::HarbourLamp => vec![measured(l.lamp_length_needed(), "m")],
        PuzzleKind::Break => {
            // Every number of runs that works, each with its own voltage. The reel's four are no secret
            // unless nothing less will do.
            let fewest = l.fewest_runs();
            let counts = (fewest..=MOST_RUNS).filter(|n| *n == fewest || *n < MOST_RUNS).map(|n| counted(n).before(COUNTED_RUNS).gap(2));
            counts.chain((fewest..=MOST_RUNS).map(|n| measured(l.near_volts_needed(n), "V"))).collect()
        }
        PuzzleKind::Cells => {
            let milliohms = Secret::near(l.rc * 1000.0, &[]).before(&["milliohm", "milliohms", "mΩ"]);
            vec![measured(l.emf, "V"), measured(l.rc, "ohm"), milliohms]
        }
        PuzzleKind::Stand => {
            // All four fuses, so that a list of them with one taken out doesn't give the answer away.
            let fuses = FUSES.iter().flat_map(|f| [counted(*f).before(AMP_WORDS), counted(*f).before(&["fuse", "fuses"]).gap(1)]);
            fuses.chain([measured(l.stand_length_needed(), "m")]).collect()
        }
        kind => unreachable!("{kind:?} is chapter 1.1's"),
    }
}

/// The numbers in plain view at one of chapter 1.2's stations: on the machines' plates, and in the
/// materials table.
fn light_plates(kind: PuzzleKind, l: &Ch2Layout) -> Vec<f64> {
    match kind {
        PuzzleKind::LongBar => vec![l.bar_amps, PILE_TOP],
        PuzzleKind::HarbourLamp => vec![l.lamp_volts, l.lamp_watts],
        PuzzleKind::Break => {
            // The table gives copper's resistivity as so much times ten to the minus eight.
            let copper = Material::Copper.properties().resistivity * 1e8;
            vec![l.core, l.far_volts, l.far_amps, l.post_top, copper]
        }
        PuzzleKind::Cells => CELL_LOADS.to_vec(),
        PuzzleKind::Stand => vec![l.stand_volts, l.bow_watts, l.side_watts],
        kind => unreachable!("{kind:?} is chapter 1.1's"),
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TutorContext {
    /// What the tier's ship is for in the story. Filled in by the game, which knows the tier.
    pub tier_goal: String,
    pub chapter_title: String,
    /// What the chapter is for in the story.
    pub chapter_goal: String,
    pub puzzle_title: String,
    /// One-line objective shown on the station console.
    pub task: String,
    /// What Vernier presents when the station first opens.
    pub presentation: Vec<String>,
    /// Clickable station Q&A topics (`ask`, joined reply) that Vernier can share.
    pub topics: Vec<(String, String)>,
    pub concepts: Vec<ConceptCard>,
    pub experiment: Option<ExperimentLine>,
    /// What the player has placed at the station in the world, in words ("the block is on the
    /// cart", "the light gate is clamped 7 m below the release point"), where something can be.
    pub placed: Option<String>,
    pub asked: Vec<AskedValue>,
    pub notebook: Vec<NotebookLine>,
    pub attempts: Vec<AttemptLine>,
    pub solved: bool,
    pub charges_left: u32,

    /// Private: the worked solution.
    pub solution_steps: Vec<String>,
    pub solution_answers: Vec<String>,
    pub solution_note: String,
    /// Private: true values of everything measurable, so the tutor can spot a mismeasurement.
    pub true_measurements: Vec<String>,

    /// Places Vernier can turn its eye to, by name. Filled in by the game, which knows where they are.
    pub landmarks: Vec<String>,
    /// The chapter's side-machines, by title, and whether each has woken: optional machines off the
    /// road that Vernier knows of and must not solve (see "Side-machines" in the game design).
    pub side_machines: Vec<(String, bool)>,

    /// Used by the leak filter, not sent to the model.
    #[serde(skip)]
    pub secrets: Vec<Secret>,
    /// Numbers the player already has; never redacted. Not sent to the model.
    #[serde(skip)]
    pub known_numbers: Vec<f64>,
}

/// Fraction either side of an answer that still counts as revealing it.
pub const SECRET_MARGIN: f64 = 0.02;

impl TutorContext {
    /// Copy what the tutor may know out of the game's state. `drafts` are the texts currently typed
    /// in the blueprint, in the order of [`Instance::inputs`].
    pub fn build(chapter: &Chapter, def: &PuzzleDef, instance: &Instance, save: &Save, drafts: &[String]) -> Self {
        let progress = save.progress(&def.id);
        let solution = instance.solution();
        let placed = instance.built(save.placed.get(&def.id).copied().unwrap_or(0));

        let mut secrets = Vec::new();
        for answer in &solution.answers {
            let mut forms = vec![(answer.quantity.value, if answer.unit == "deg" { "rad" } else { answer.unit.as_str() })];
            if let Some(unit) = physics_core::units::lookup_unit(&answer.unit)
                && unit.value != 1.0
            {
                forms.push((answer.quantity.value / unit.value, answer.unit.as_str()));
            }
            for (v, unit) in forms {
                // Lengths here are whole metres, counted in blocks: a bare whole number may be one.
                let whole_needs = if unit == "m" { &[][..] } else { spellings(unit) };
                secrets.push(Secret::near(v, whole_needs));
            }
        }
        if instance.kind == PuzzleKind::Channel {
            // One or two stacks work, each with its own speed. A stack is a small whole number, too
            // common to redact on its own: guard it where it counts blocks, and guard the release height
            // it gives, in metres. Guard each stack's speed closely, and the speeds across all of them
            // in m/s.
            secrets.clear();
            let layout = instance.helm();
            let stacks = layout.channel_stacks();
            for stack in stacks.clone() {
                let stack_f = stack as f64;
                secrets.push(Secret::between(stack_f - 0.01, stack_f + 0.01).before(COUNTED_BLOCKS).gap(2));
                for height in [stack_f, layout.ledge_h as f64 + stack_f] {
                    secrets.push(Secret::between(height * (1.0 - SECRET_MARGIN) - 0.15, height * (1.0 + SECRET_MARGIN) + 0.15).before(LENGTH_WORDS));
                }
                secrets.push(Secret::near(layout.channel_speed_needed(stack), SPEED_WORDS));
            }
            let (fast, slow) = (layout.channel_speed_needed(*stacks.start()), layout.channel_speed_needed(*stacks.end()));
            secrets.push(Secret::between(slow * (1.0 - SECRET_MARGIN), fast * (1.0 + SECRET_MARGIN)).before(SPEED_WORDS));
        }
        if instance.kind == PuzzleKind::Ridge {
            // Many angle and speed pairs work here, so guard the whole working window.
            let layout = instance.helm();
            let (min, max) = layout.ridge_angle_window();
            let speed_at = |angle: f64| physics_core::ballistics::level_speed(layout.pad_centre, angle, layout.g);
            secrets.push(Secret::between(min.to_degrees(), max.to_degrees()).before(ANGLE_WORDS));
            secrets.push(Secret::between(speed_at(min), speed_at(max)).before(SPEED_WORDS));
        }

        if is_light(instance.kind) {
            secrets = light_secrets(instance.kind, instance.light());
        }

        let mut known_numbers: Vec<f64> = save.notebook.entries.iter().map(|e| e.quantity.value).collect();
        // What the player committed in this puzzle's tests, in SI and in the unit it was shown in,
        // so Vernier can repeat a near miss back to them.
        for value in progress.attempts.iter().flat_map(|a| &a.values) {
            known_numbers.push(value.quantity.value);
            if let Some(unit) = physics_core::units::lookup_unit(&value.unit)
                && unit.value != 0.0
            {
                known_numbers.push(value.quantity.value / unit.value);
            }
        }
        if instance.kind == PuzzleKind::Ridge {
            known_numbers.push(instance.helm().v_max);
        }
        if instance.kind == PuzzleKind::Chase {
            // The haul cart's rating, printed on the station.
            known_numbers.push(physics_core::puzzle::Ch1Layout::CART_TOP_SPEED);
        }
        if instance.kind == PuzzleKind::Channel {
            // On the launcher's rating plate, in plain view.
            known_numbers.extend([instance.helm().channel_speed_min, instance.helm().channel_speed_max]);
        }
        if is_light(instance.kind) {
            // A plate's number that is also a count to guard (3 A, 3 runs) stays out: the count is only
            // ever taken for one with its own word after it, so the plate can still be read out.
            let counts: Vec<&Secret> = secrets.iter().filter(|s| !s.only_before.is_empty()).collect();
            let plates = light_plates(instance.kind, instance.light());
            known_numbers.extend(plates.into_iter().filter(|v| !counts.iter().any(|s| (s.low..=s.high).contains(v))));
        }
        // The experiment's question and choices are on the player's screen (the ridge's names its
        // two angles, which may fall inside the working window).
        if let Some(demo) = &def.demo {
            for text in std::iter::once(&demo.question).chain(&demo.choices) {
                known_numbers.extend(crate::filter::number_values(text));
            }
        }

        TutorContext {
            tier_goal: String::new(),
            chapter_title: chapter.title.clone(),
            chapter_goal: chapter.goal.clone(),
            puzzle_title: def.title.clone(),
            task: def.task.clone(),
            presentation: def.dialogue.present.iter().map(|l| l.text.clone()).collect(),
            topics: def.dialogue.topics.iter().map(|t| (t.ask.clone(), t.lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join(" "))).collect(),
            concepts: def
                .concepts
                .iter()
                .filter_map(|id| chapter.concept(id))
                .map(|c| ConceptCard {
                    title: c.title.clone(),
                    card: c.card.clone(),
                    derivation: c.derivation.clone(),
                    found: save.is_found(chapter, &c.id),
                    hint: c.hint.clone(),
                })
                .collect(),
            experiment: def.demo.as_ref().map(|demo| ExperimentLine {
                question: demo.question.clone(),
                choices: demo.choices.clone(),
                answer: demo.reveal.clone(),
                watched: save.demo_watched(&def.id),
                guess: save.first_guess(&def.id).and_then(|i| demo.choices.get(i).cloned()),
            }),
            placed: placed.clone(),
            asked: instance
                .inputs()
                .iter()
                .enumerate()
                .map(|(i, spec)| AskedValue {
                    label: spec.label.to_string(),
                    dimension: if spec.unit == "deg" { "an angle (enter with 'deg')".to_string() } else { spec.dim.describe() },
                    draft: drafts.get(i).cloned().unwrap_or_default(),
                    built: (spec.source == InputSource::Placed).then(|| placed.clone().unwrap_or_default()),
                })
                .collect(),
            notebook: save
                .notebook
                .entries
                .iter()
                .map(|e| NotebookLine { name: e.name.clone(), label: e.label.clone(), value: e.quantity.display(), source: e.source.clone() })
                .collect(),
            attempts: progress
                .attempts
                .iter()
                .map(|a| AttemptLine {
                    committed: a.values.iter().map(|v| format!("{} = {}", v.label, v.quantity.display_in(&v.unit))).collect(),
                    pass: a.pass,
                    headline: a.headline.clone(),
                    detail: a.detail.clone(),
                })
                .collect(),
            solved: progress.solved,
            charges_left: save.charges_left(chapter, &def.id),
            solution_steps: solution.steps.clone(),
            solution_answers: solution.answers.iter().map(|a| format!("{} = {}", a.label, a.quantity.display_in(&a.unit))).collect(),
            solution_note: solution.note.clone(),
            true_measurements: instance.givens().iter().map(|g| format!("{} = {}", g.label, g.quantity.display())).collect(),
            landmarks: Vec::new(),
            side_machines: chapter.sides.iter().map(|side| (side.title.clone(), save.side_woken(&side.id))).collect(),
            secrets,
            known_numbers,
        }
    }
}
