//! The meter: click two contacts for the voltage between them, or one conductor for the current through
//! it. It is brought out with `V` as the ruler is with `R`, and only one of the two is out at a time.
//!
//! It reads the circuit as it stands (see `physics_core::first_light`), and only where a puzzle's
//! Investigate line sends the player. Its range for resistance burned out in the crash, so a resistance is
//! always the player's own `V / I`.

use crate::island::Sites;
use crate::ruler::Ruler;
use crate::state::{Game, Mode, Ui, not_paused};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_egui::input::EguiWantsInput;
use physics_core::first_light::{Ch2Layout, Conductor, Contact, Cradle};
use physics_core::puzzle::PuzzleKind;
use physics_core::units::Quantity;

/// What a click of the meter lands on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Touch {
    Contact(Contact),
    Clip(Conductor),
}

/// A place the meter can be put.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Probe {
    pub at: Vec3,
    pub touch: Touch,
    pub label: &'static str,
}

/// A finished reading.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    /// What was read, as the notebook will name it.
    pub what: String,
    /// `None` between two contacts that nothing joins.
    pub quantity: Option<Quantity>,
    /// The first letter of the name it is noted under.
    pub prefix: &'static str,
}

#[derive(Resource, Default)]
pub struct Meter {
    /// Taking contacts: clicks in the world go to the meter.
    pub active: bool,
    pub first: Option<Probe>,
    pub hover: Option<Probe>,
    /// Viewport position of `hover`, for the label beside the cursor.
    pub hover_screen: Option<Vec2>,
    pub reading: Option<Reading>,
    /// The notebook name the reading was saved under.
    pub noted: Option<String>,
}

impl Meter {
    pub fn start(&mut self) {
        *self = Meter { active: true, ..Meter::default() };
    }

    pub fn put_away(&mut self) {
        *self = Meter::default();
    }

    /// Whether the meter is on screen: taking contacts, or showing a reading.
    pub fn in_use(&self) -> bool {
        self.active || self.reading.is_some()
    }

    /// Bring it out, or put it away. The ruler goes back in the bag: one instrument is out at a time.
    pub fn toggle(&mut self, ruler: &mut Ruler) {
        if self.in_use() {
            self.put_away();
        } else {
            ruler.put_away();
            self.start();
        }
    }

    /// Touch a contact or clip round a conductor. A current is read at once; a voltage takes a second
    /// contact.
    pub fn pick(&mut self, probe: Probe, layout: &Ch2Layout, cradle: Cradle) {
        let tray = match cradle.blocks {
            0 => "tray empty".to_string(),
            1 => "1 block in the tray".to_string(),
            n => format!("{n} blocks in the tray"),
        };
        let reading = match (probe.touch, self.first.map(|p| p.touch)) {
            (Touch::Clip(conductor), _) => Reading {
                what: match conductor {
                    Conductor::Sample => "current through the sample bar".into(),
                    Conductor::Tray => format!("current from the pack, {tray}"),
                },
                quantity: Some(layout.meter_amps(conductor, cradle)),
                prefix: "i",
            },
            (Touch::Contact(contact), None) => {
                self.first = Some(Probe { touch: Touch::Contact(contact), ..probe });
                return;
            }
            // The same contact again: still waiting for the other one.
            (Touch::Contact(b), Some(Touch::Contact(a))) if a == b => return,
            (Touch::Contact(b), Some(Touch::Contact(a))) => Reading {
                what: match b {
                    Contact::Sample(_) => "voltage across the sample bar".into(),
                    Contact::Held(_) => "voltage the pile holds for the harbour lamp".into(),
                    Contact::Pack(_) => format!("voltage across the pack, {tray}"),
                },
                quantity: layout.meter_volts(a, b, cradle),
                prefix: "v",
            },
            (Touch::Contact(_), Some(Touch::Clip(_))) => unreachable!("a clip is never a first contact"),
        };
        *self = Meter { reading: Some(reading), first: self.first, ..Meter::default() };
    }
}

/// What stands in the cradle, by the save.
pub fn cradle(game: &Game) -> Cradle {
    Cradle::from_saved(game.placed(game.puzzle_of(PuzzleKind::Cells)))
}

/// Everywhere the meter can be put now: the contacts and conductors of the machines that are open.
pub fn probes(sites: &Sites, game: &Game) -> Vec<Probe> {
    let b = &sites.branch;
    let open = |kind: PuzzleKind| game.unlocked(game.puzzle_of(kind));
    let up = Vec3::Y * 0.12;
    let contact = |at: Vec3, contact: Contact, label: &'static str| Probe { at: at + up, touch: Touch::Contact(contact), label };
    let clip = |at: Vec3, conductor: Conductor, label: &'static str| Probe { at: at + up, touch: Touch::Clip(conductor), label };
    let mut out = Vec::new();
    if open(PuzzleKind::LongBar) {
        out.push(contact(b.sample[0], Contact::Sample(false), "Sample bar: near contact"));
        out.push(contact(b.sample[1], Contact::Sample(true), "Sample bar: far contact"));
        out.push(clip((b.sample[0] + b.sample[1]) / 2.0, Conductor::Sample, "Sample bar: clip round it"));
    }
    if open(PuzzleKind::HarbourLamp) {
        out.push(contact(b.held[0], Contact::Held(false), "Harbour lamp: contact from the pile"));
        out.push(contact(b.held[1], Contact::Held(true), "Harbour lamp: contact back to the pile"));
    }
    if open(PuzzleKind::Cells) && cradle(game).pack {
        let half = Vec3::X * (crate::fittings::PACK_SIZE.x / 2.0);
        let middle = b.cradle + Vec3::Y * (crate::fittings::PACK_SIZE.y / 2.0);
        out.push(contact(middle - half, Contact::Pack(false), "Pack: west contact"));
        out.push(contact(middle + half, Contact::Pack(true), "Pack: east contact"));
        out.push(clip(b.tray[0] - Vec3::X, Conductor::Tray, "Tray: clip round its start"));
    }
    out
}

/// How close, in screen pixels, the cursor must be to a contact to take it.
const SNAP_PIXELS: f32 = 26.0;

pub struct MeterPlugin;

impl Plugin for MeterPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Meter>()
            .add_systems(Update, (tidy, aim.run_if(in_state(Mode::Playing)).run_if(not_paused), draw.run_if(in_state(Mode::Playing))).chain());
    }
}

/// It goes away with the console it was brought out at, and when the ruler comes out.
fn tidy(mut meter: ResMut<Meter>, ruler: Res<Ruler>, ui: Res<Ui>, mut open: Local<bool>) {
    let closed = *open && ui.station.is_none();
    *open = ui.station.is_some();
    if meter.in_use() && (closed || ruler.in_use()) {
        meter.put_away();
    }
}

#[allow(clippy::too_many_arguments)]
fn aim(
    mut meter: ResMut<Meter>,
    sites: Res<Sites>,
    game: Res<Game>,
    sim: Res<crate::sim::Sim>,
    beam: Res<crate::beam::Beam>,
    waking: Res<crate::waking::Waking>,
    wants: Res<EguiWantsInput>,
    buttons: Res<ButtonInput<MouseButton>>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut cues: Option<ResMut<Messages<crate::audio::Sound>>>,
) {
    if !meter.active {
        return;
    }
    meter.hover = None;
    meter.hover_screen = None;
    if wants.wants_any_pointer_input() || crate::ui::hud_hidden(&waking, &sim, &beam) {
        return;
    }
    let Some(cursor) = window.cursor_position() else { return };
    let (camera, camera_transform) = *camera;
    let nearest = probes(&sites, &game)
        .into_iter()
        .filter_map(|probe| {
            let on_screen = camera.world_to_viewport(camera_transform, probe.at).ok()?;
            let distance = on_screen.distance(cursor);
            (distance <= SNAP_PIXELS).then_some((distance, on_screen, probe))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0));
    meter.hover = nearest.map(|(_, _, probe)| probe);
    meter.hover_screen = nearest.map(|(_, on_screen, _)| on_screen);
    if buttons.just_pressed(MouseButton::Left)
        && let Some(probe) = meter.hover
    {
        meter.pick(probe, &game.light, cradle(&game));
        let second = meter.reading.is_some();
        crate::audio::emit(cues.as_deref_mut(), crate::audio::Cue::RulerPick { snapped: true, second });
    }
}

/// While it is out, every place it can be put is marked: a ball at a contact, a ring round a conductor.
fn draw(meter: Res<Meter>, sites: Res<Sites>, game: Res<Game>, mut gizmos: Gizmos) {
    if !meter.in_use() {
        return;
    }
    let (plain, chosen) = (Color::srgb(1.0, 0.9, 0.2), Color::srgb(0.2, 0.95, 1.0));
    if meter.active {
        for probe in probes(&sites, &game) {
            let colour = if meter.hover == Some(probe) { Color::WHITE } else { plain };
            match probe.touch {
                Touch::Contact(_) => {
                    gizmos.sphere(probe.at, 0.2, colour);
                }
                Touch::Clip(_) => {
                    gizmos.circle(Isometry3d::new(probe.at, Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)), 0.55, colour);
                }
            }
        }
    }
    if let Some(first) = &meter.first {
        gizmos.sphere(first.at, 0.24, chosen);
        if let Some(hover) = &meter.hover {
            gizmos.line(first.at, hover.at, chosen);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn probe(touch: Touch) -> Probe {
        Probe { at: Vec3::ZERO, touch, label: "" }
    }

    #[test]
    fn a_voltage_takes_two_contacts_and_a_current_one_clip() {
        let light = Ch2Layout::generate(3);
        let empty = Cradle::default();
        let mut meter = Meter::default();
        meter.start();
        meter.pick(probe(Touch::Contact(Contact::Sample(false))), &light, empty);
        assert!(meter.active && meter.reading.is_none());
        // The same contact twice is not a reading.
        meter.pick(probe(Touch::Contact(Contact::Sample(false))), &light, empty);
        assert!(meter.reading.is_none());
        meter.pick(probe(Touch::Contact(Contact::Sample(true))), &light, empty);
        let reading = meter.reading.clone().unwrap();
        assert_eq!((reading.prefix, reading.quantity.unwrap().value), ("v", light.idle));
        assert!(!meter.active && meter.in_use());

        meter.start();
        meter.pick(probe(Touch::Clip(Conductor::Sample)), &light, empty);
        let amps = meter.reading.clone().unwrap().quantity.unwrap().value;
        assert!((light.idle / amps / light.sample as f64 / light.rm - 1.0).abs() < 0.006);

        // Contacts of two different machines have nothing between them to read.
        meter.start();
        meter.pick(probe(Touch::Contact(Contact::Sample(false))), &light, empty);
        meter.pick(probe(Touch::Contact(Contact::Held(true))), &light, empty);
        assert_eq!(meter.reading.clone().unwrap().quantity, None);
    }

    #[test]
    fn the_meter_and_the_ruler_are_never_out_together() {
        let (mut meter, mut ruler) = (Meter::default(), Ruler::default());
        ruler.start();
        meter.toggle(&mut ruler);
        assert!(meter.active && !ruler.in_use());
        meter.toggle(&mut ruler);
        assert!(!meter.in_use());
    }

    #[test]
    fn only_the_open_machines_have_contacts() {
        let mut game = Game::for_test(5);
        let (_, sites) = crate::island::build(&game.layout, &game.light);
        assert!(probes(&sites, &game).is_empty(), "nothing before the tutorial");
        game.solve_for_test(0);
        assert_eq!(probes(&sites, &game).len(), 3);
        for kind in [PuzzleKind::LongBar, PuzzleKind::HarbourLamp, PuzzleKind::Break] {
            game.solve_for_test(game.puzzle_of(kind));
        }
        assert_eq!(probes(&sites, &game).len(), 5, "the pack isn't in the cradle yet");
        let id = game.def(game.puzzle_of(PuzzleKind::Cells)).id.clone();
        game.save.placed.insert(id, Cradle { blocks: 0, pack: true }.to_saved());
        assert_eq!(probes(&sites, &game).len(), 8);
    }
}
