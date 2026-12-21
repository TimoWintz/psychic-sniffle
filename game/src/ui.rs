//! Interface panels: the dock at the top left (heads-up display, notebook and calculator), the
//! handbook beside it (its pages are drawn by `handbook`),
//! the station, the ruler's reading, and the body of the conversation with Vernier (drawn by the
//! companion, attached to Vernier's eye).
//!
//! The notebook, the handbook and Vernier are always on screen. Reduced, they show only their header
//! (Vernier: its eye); their key, or a click on the header, expands and reduces them. The handbook has
//! its own place beside the dock's column, where it opens downward to read at full height.

use crate::carry::Carry;
use crate::companion::Landmarks;
use crate::meter::Meter;
use crate::ruler::Ruler;
use crate::sim::{CLIFF_DROP_TIME, CRAWLER_TIME, LOW_DROP_TIME, Request, Sim, StopwatchCue, StopwatchState, StopwatchToast};
use crate::state::{CHAPTERS, Game, HELM, InputTarget, Mode, PER_CHAPTER, PUZZLES, SessionAction, SessionControl, Ui, place_of};
use crate::tutor_bridge::Vernier;
use crate::waking::Waking;
use avian3d::prelude::{Physics, PhysicsTime};
use bevy::app::AppExit;
use bevy::prelude::*;
use bevy_egui::input::EguiWantsInput;
use bevy_egui::{EguiContext, EguiContexts, EguiInput, EguiInputSet, EguiPreUpdateSet, EguiPrimaryContextPass, egui};
use egui::{Align2, Color32, RichText};
use physics_core::ballistics::FlightEnd;
use physics_core::content::PuzzleDef;
use physics_core::expr::{evaluate, is_function};
use physics_core::first_light::{CELL_LOADS, COPPER_BARS, FUSES, LAMP_SLIDE, MOST_RUNS, MOST_TRAY, PILE_TOP, STAND_SLIDE, is_light};
use physics_core::notebook::{Entry, source};
use physics_core::progress::Attempt;
use physics_core::puzzle::{Ch1Layout, InputSource, Inputs, Instance, Outcome, Playback, PuzzleKind};
use physics_core::units::{Dim, Quantity, lookup_unit, sig};
use tutor::Turn;

pub(crate) const GOOD: Color32 = Color32::from_rgb(110, 220, 130);
pub(crate) const WARN: Color32 = Color32::from_rgb(240, 190, 80);
pub(crate) const BAD: Color32 = Color32::from_rgb(240, 110, 100);
pub(crate) const DIM: Color32 = Color32::from_rgb(160, 165, 175);
/// Vernier's colour, the cyan of its eye, for its words in the panels.
pub(crate) const VERNIER: Color32 = Color32::from_rgb(110, 205, 240);

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Ui>()
            .add_systems(PreUpdate, keep_tab_from_egui.after(EguiInputSet::WriteEguiEvents).before(EguiPreUpdateSet::BeginPass))
            .add_systems(Update, (hotkeys, sync_pause_physics).chain().run_if(in_state(Mode::Playing)))
            .add_systems(EguiPrimaryContextPass, (style, draw.after(style).run_if(in_state(Mode::Playing))));
    }
}

/// Tab advances Vernier's lines (see `companion::advance_speech`), so egui only sees it while a text
/// field has focus. Otherwise egui would use it to give keyboard focus to the first button on
/// screen, and while a button holds focus the game ignores the keyboard: the player could not walk
/// until Esc cleared it.
fn keep_tab_from_egui(mut contexts: Query<(&mut EguiContext, &mut EguiInput)>) {
    for (mut ctx, mut input) in &mut contexts {
        if !ctx.get_mut().text_edit_focused() {
            input.events.retain(|event| !matches!(event, egui::Event::Key { key: egui::Key::Tab, .. }));
        }
    }
}

/// Keep the physics clock paused while the pause menu is open.
fn sync_pause_physics(ui: Res<Ui>, mut physics: ResMut<Time<Physics>>) {
    if ui.paused {
        physics.pause();
    } else {
        physics.unpause();
    }
}

/// Width of the dock's panels when expanded, and of its headers when reduced.
const DOCK_WIDTH: f32 = 460.0;
const DOCK_HEADER_WIDTH: f32 = 250.0;
/// Height kept free at the bottom of the screen for Vernier's eye, and how much more while the ruler's
/// card is up (the eye rises above it).
const DOCK_BOTTOM_RESERVE: f32 = 170.0;
const DOCK_RULER_RESERVE: f32 = 140.0;
/// And while Vernier's conversation is open above the eye.
const DOCK_VERNIER_RESERVE: f32 = 190.0;
/// The handbook's reading window: its width, and the height kept free under it for the hints.
const HANDBOOK_WIDTH: f32 = 540.0;
/// Where the handbook starts: clear of the column's widest panel, whose frame adds its margins and
/// border to the dock's width, with a gap like the one between the column's panels.
const HANDBOOK_LEFT: f32 = 10.0 + DOCK_WIDTH + 2.0 * (6.0 + 1.0) + 10.0;
const HANDBOOK_BOTTOM_RESERVE: f32 = 80.0;

/// Whether HUD panels and their hotkeys are suppressed for an unobstructed view of a wake, station
/// run, or beam swing.
pub fn hud_hidden(waking: &Waking, sim: &Sim, beam: &crate::beam::Beam) -> bool {
    waking.playing() || sim.busy() || beam.animating()
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn hotkeys(
    keys: Res<ButtonInput<KeyCode>>,
    wants: Res<EguiWantsInput>,
    waking: Res<Waking>,
    sim: Res<Sim>,
    beam: Res<crate::beam::Beam>,
    mut ui: ResMut<Ui>,
    mut ruler: ResMut<Ruler>,
    mut meter: ResMut<Meter>,
) {
    if ui.paused {
        if keys.just_pressed(KeyCode::Escape) {
            ui.paused = false;
        }
        return;
    }
    if wants.wants_any_keyboard_input() || waking.playing() {
        return;
    }
    if keys.just_pressed(KeyCode::Escape) {
        handle_escape(&mut ui, &mut ruler, &mut meter);
        return;
    }
    if hud_hidden(&waking, &sim, &beam) {
        return;
    }
    if keys.just_pressed(KeyCode::KeyN) {
        ui.notebook_open = !ui.notebook_open;
        if !ui.notebook_open {
            clear_rename(&mut ui);
        }
    }
    if keys.just_pressed(KeyCode::KeyH) {
        ui.handbook_open = !ui.handbook_open;
        // Opening it with a new page waiting opens it at that page.
        if ui.handbook_open {
            ui.handbook_focus = ui.unread_pages.last().cloned();
        }
    }
    if keys.just_pressed(KeyCode::KeyT) {
        ui.tutor_open = !ui.tutor_open;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        meter.put_away();
        toggle_ruler(&mut ruler);
    }
    if keys.just_pressed(KeyCode::KeyV) {
        meter.toggle(&mut ruler);
    }
    if !ui.at_console() && keys.any_just_pressed([KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD]) {
        if ruler.finished() {
            ruler.put_away();
        }
        if meter.reading.is_some() {
            meter.put_away();
        }
    }
    if keys.just_pressed(KeyCode::F1) {
        ui.controls_open = !ui.controls_open;
    }
}

/// Toggle the ruler with R: start a new measurement, or put the ruler away whether it is still
/// taking points or showing a finished reading.
fn toggle_ruler(ruler: &mut Ruler) {
    if ruler.in_use() {
        ruler.put_away();
    } else {
        ruler.start();
    }
}

/// Handle an Esc press while playing: dismiss one layer at a time (ruler or meter, console, open panels),
/// then toggle the pause menu.
fn handle_escape(ui: &mut Ui, ruler: &mut Ruler, meter: &mut Meter) {
    if ui.paused {
        ui.paused = false;
    } else if ruler.in_use() {
        ruler.put_away();
    } else if meter.in_use() {
        meter.put_away();
    } else if ui.at_console() {
        ui.station = None;
        ui.beam_open = false;
        ui.matching_open = false;
        ui.skiff_open = false;
    } else if ui.notebook_open || ui.handbook_open || ui.tutor_open || ui.controls_open {
        ui.notebook_open = false;
        ui.handbook_open = false;
        ui.tutor_open = false;
        ui.controls_open = false;
        clear_rename(ui);
    } else {
        ui.paused = true;
    }
}

fn clear_rename(ui: &mut Ui) {
    ui.renaming_entry = None;
    ui.focus_rename = false;
    ui.rename_submit_error = None;
}

/// Record a HUD panel's screen rectangle so Vernier's world-space labels stay clear of it.
fn record_rect(ui_state: &mut Ui, rect: egui::Rect) {
    ui_state.occupied.push([rect.min.x, rect.min.y, rect.max.x, rect.max.y]);
}

/// The interface's scale, set once for the menu and the game alike.
pub fn style(mut contexts: EguiContexts, mut done: Local<bool>) -> Result {
    if !*done {
        contexts.ctx_mut()?.set_zoom_factor(1.15);
        *done = true;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub fn draw(
    mut contexts: EguiContexts,
    mut game: ResMut<Game>,
    mut ui_state: ResMut<Ui>,
    mut sim: ResMut<Sim>,
    (mut ruler, mut meter): (ResMut<Ruler>, ResMut<Meter>),
    carry: Res<Carry>,
    waking: Res<Waking>,
    (beam, circuits): (Res<crate::beam::Beam>, Option<Res<crate::circuitry::Circuitry>>),
    companion: Res<crate::companion::Companion>,
    mut session: ResMut<SessionControl>,
    mut exit: MessageWriter<AppExit>,
    mut audio_settings: Option<ResMut<crate::audio::AudioSettings>>,
    mut audio_ctrl: Option<ResMut<crate::audio::AudioControl>>,
    mut cues: Option<ResMut<Messages<crate::audio::Sound>>>,
) -> Result {
    let ctx = contexts.ctx_mut()?.clone();
    // Reborrow once so the panels can borrow fields separately.
    let (game, ui_state, sim, ruler, meter) = (&mut *game, &mut *ui_state, &mut *sim, &mut *ruler, &mut *meter);
    ui_state.occupied.clear();

    if ui_state.paused {
        pause_menu(&ctx, game, ui_state, &mut session, &mut exit, audio_settings.as_deref_mut(), audio_ctrl.as_deref_mut(), cues.as_deref_mut());
        return Ok(());
    }

    // While a wake plays behind letterbox bars, or while a station run (experiment, measurement,
    // committed test, or beam release) plays out, hide the HUD panels for a clear view.
    if hud_hidden(&waking, sim, &beam) {
        if let Some(cue) = sim.approach_cue() {
            approach_badge(&ctx, cue);
        } else if let Some(sw) = sim.stopwatch_cue(&game.layout) {
            stopwatch_badge(&ctx, sw);
        }
        if let Some((at, text)) = circuits.as_ref().and_then(|c| c.reading.as_ref()) {
            badge(&ctx, "clipped-meter", *at, text, WARN);
        }
        return Ok(());
    }

    if let Some(toast) = &sim.stopwatch_toast {
        stopwatch_toast_badge(&ctx, toast);
    }

    if !ui_state.notebook_open && ui_state.renaming_entry.is_some() {
        clear_rename(ui_state);
    }

    let panel_hidden = companion.hiding_console_panel();
    dock(&ctx, game, ui_state, ruler, meter);
    hints(&ctx, game, &waking, ui_state, ruler, meter, &carry);
    controls_help(&ctx, ui_state, panel_hidden);
    if let Some(puzzle) = ui_state.station
        && !panel_hidden
    {
        station_panel(&ctx, game, ui_state, sim, ruler, meter, puzzle);
    }
    if ui_state.skiff_open && !panel_hidden {
        skiff_panel(&ctx, game, ui_state, &mut session, cues.as_deref_mut());
    }
    if ruler.in_use() {
        ruler_panel(&ctx, game, ui_state, ruler);
    }
    if ruler.active {
        ruler_hover_label(&ctx, ruler);
    }
    if meter.in_use() {
        meter_panel(&ctx, game, ui_state, meter);
    }
    if let (true, Some(hover), Some(at)) = (meter.active, &meter.hover, meter.hover_screen) {
        badge(&ctx, "meter-hover", at, hover.label, WARN);
    }
    if !ui_state.at_console() {
        carry_badge(&ctx, &carry);
    }
    if ui_state.handbook_open {
        ui_state.handbook_was_open = true;
    } else if ui_state.handbook_was_open {
        // New pages count as read once the handbook has been opened and reduced again.
        ui_state.handbook_was_open = false;
        ui_state.unread_pages.clear();
    }
    Ok(())
}

/// Small bottom pill shown while the continuously walking crawler approaches its trigger mark.
fn approach_badge(ctx: &egui::Context, text: &str) {
    egui::Area::new(egui::Id::new("crawler-approach")).anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -24.0)).interactable(false).show(ctx, |ui| {
        egui::Frame::NONE
            .fill(Color32::from_rgba_unmultiplied(16, 20, 28, 200))
            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(70, 86, 108)))
            .corner_radius(6.0)
            .inner_margin(egui::Margin::symmetric(14, 7))
            .show(ui, |ui| {
                ui.label(RichText::new(text).color(Color32::from_rgb(225, 232, 240)));
            });
    });
}

/// Live stopwatch readout shown during a timed crawler run or quarry stone drop.
fn stopwatch_badge(ctx: &egui::Context, sw: StopwatchCue) {
    let (time_text, border, accent, status) = match sw.state {
        StopwatchState::Armed => ("0.00 s".to_string(), Color32::from_rgb(90, 104, 124), DIM, "Ready"),
        StopwatchState::Running(s) => (format!("{s:.2} s"), VERNIER, Color32::from_rgb(235, 244, 252), "Timing"),
        StopwatchState::Stopped(s) => (format!("{s:.2} s"), GOOD, GOOD, "Recorded"),
    };
    egui::Area::new(egui::Id::new("live-stopwatch")).anchor(Align2::CENTER_BOTTOM, egui::vec2(0.0, -24.0)).interactable(false).show(ctx, |ui| {
        egui::Frame::NONE
            .fill(Color32::from_rgba_unmultiplied(14, 20, 30, 220))
            .stroke(egui::Stroke::new(1.2, border))
            .corner_radius(6.0)
            .inner_margin(egui::Margin::symmetric(16, 8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("Stopwatch · {}", sw.label)).color(DIM));
                    ui.add_space(6.0);
                    ui.label(RichText::new(time_text).size(18.0).strong().monospace().color(accent));
                    ui.add_space(6.0);
                    ui.label(RichText::new(status).small().color(border));
                });
            });
    });
}

/// Brief confirmation pill shown after a stopwatch reading finishes and is saved to the notebook.
fn stopwatch_toast_badge(ctx: &egui::Context, toast: &StopwatchToast) {
    let alpha = (toast.left / 0.45).clamp(0.0, 1.0);
    let note = if toast.is_new { "Saved to notebook (N)" } else { "Already in notebook (N)" };
    egui::Area::new(egui::Id::new("stopwatch-toast")).order(egui::Order::Foreground).anchor(Align2::CENTER_TOP, [0.0, 14.0]).interactable(false).show(
        ctx,
        |ui| {
            ui.set_opacity(alpha);
            egui::Frame::window(ui.style()).stroke(egui::Stroke::new(1.2, GOOD)).inner_margin(egui::Margin::symmetric(14, 7)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("{} ·", toast.label)).color(DIM));
                    ui.label(RichText::new(format!("{} = {}", toast.var_name, toast.reading.display())).strong().monospace().color(GOOD));
                    ui.label(RichText::new(format!("· {note}")).small().color(DIM));
                });
            });
        },
    );
}

/// Centered pause overlay with Resume, Main menu, Audio controls, and Quit game actions.
#[allow(clippy::too_many_arguments)]
fn pause_menu(
    ctx: &egui::Context,
    game: &Game,
    ui_state: &mut Ui,
    session: &mut SessionControl,
    exit: &mut MessageWriter<AppExit>,
    audio_settings: Option<&mut crate::audio::AudioSettings>,
    audio_ctrl: Option<&mut crate::audio::AudioControl>,
    cues: Option<&mut Messages<crate::audio::Sound>>,
) {
    let screen = ctx.content_rect();
    egui::Area::new(egui::Id::new("pause-veil")).order(egui::Order::Middle).fixed_pos(screen.min).interactable(true).show(ctx, |ui| {
        let (rect, _) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
        ui.painter().rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(8, 12, 20, 155));
    });

    let solved = (0..PUZZLES).filter(|&i| game.solved(i)).count();
    let progress = format!("{} · {solved} of {PUZZLES} puzzles solved", game.slot_label());

    egui::Area::new(egui::Id::new("pause-menu")).order(egui::Order::Foreground).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).movable(false).show(ctx, |ui| {
        egui::Frame::window(ui.style()).inner_margin(egui::Margin::symmetric(26, 22)).show(ui, |ui| {
            ui.set_width(310.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("Paused").size(26.0).strong().color(Color32::from_rgb(240, 242, 245)));
                ui.add_space(4.0);
                ui.label(RichText::new(progress).color(DIM));
                ui.label(RichText::new("Progress saves automatically.").small().color(DIM));
                if let Some(problem) = &game.save_problem {
                    ui.add_space(6.0);
                    ui.colored_label(BAD, problem);
                }
                ui.add_space(16.0);
                let size = egui::vec2(260.0, 36.0);
                let mut clicked = false;
                // No click for Resume: lifting the pause already plays the close toggle.
                if ui.add(egui::Button::new(RichText::new("Resume").size(16.0).strong()).min_size(size)).clicked() {
                    ui_state.paused = false;
                }
                ui.add_space(8.0);
                if ui.add(egui::Button::new(RichText::new("Main menu").size(16.0)).min_size(size)).clicked() {
                    clicked = true;
                    session.pending = Some(SessionAction::ReturnToMenu);
                }
                ui.add_space(8.0);
                if ui.add(egui::Button::new(RichText::new("Quit game").size(16.0)).min_size(size)).clicked() {
                    clicked = true;
                    exit.write(AppExit::Success);
                }
                if clicked {
                    crate::audio::emit(cues, crate::audio::Cue::UiClick);
                }
                if let (Some(settings), Some(ctrl)) = (audio_settings, audio_ctrl) {
                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Audio").strong());
                        ui.add_space(4.0);
                        crate::audio::draw_audio_controls(ui, settings, ctrl);
                    });
                }
                ui.add_space(10.0);
                ui.label(RichText::new("Press Esc to resume").small().color(DIM));
            });
        });
    });
}

/// What the tier is for, over both panels that say where the player stands.
fn tier_line(game: &Game) -> String {
    let tier = &game.curriculum.tier;
    format!("Tier {} · {}", tier.number, tier.goal)
}

/// How far a chapter has got, a mark for each puzzle: solved, open, or still locked.
fn chapter_marks(game: &Game, chapter: usize) -> String {
    (0..PER_CHAPTER)
        .map(|i| {
            let puzzle = chapter * PER_CHAPTER + i;
            if game.solved(puzzle) {
                "■ "
            } else if game.unlocked(puzzle) {
                "□ "
            } else {
                "· "
            }
        })
        .collect()
}

/// One chapter in the dock: its name and marks, and the job to do next in it. The chapter the player is
/// working in stands out.
fn chapter_goal(ui: &mut egui::Ui, game: &Game, chapter: usize, working: bool) {
    let def = &game.curriculum.chapters[chapter];
    let title = RichText::new(format!("{}  {}   {}", def.id, def.title, chapter_marks(game, chapter)));
    ui.label(if working { title.strong() } else { title });
    match game.next_in(chapter) {
        Some(next) if game.unlocked(next) => {
            ui.label(RichText::new(format!("Next: {}", game.def(next).task)).color(if working { Color32::from_rgb(225, 230, 238) } else { DIM }))
        }
        Some(_) => ui.label(RichText::new(&def.goal).color(DIM)),
        None => ui.label(RichText::new(format!("{} installed.", def.part)).color(GOOD)),
    };
}

/// The column at the top left: where the chapters stand, then the notebook. Its place is fixed.
fn dock(ctx: &egui::Context, game: &mut Game, ui_state: &mut Ui, ruler: &mut Ruler, meter: &mut Meter) {
    let screen = ctx.content_rect();
    let reserve = DOCK_BOTTOM_RESERVE
        + if ruler.in_use() || meter.in_use() { DOCK_RULER_RESERVE } else { 0.0 }
        + if ui_state.tutor_open { DOCK_VERNIER_RESERVE } else { 0.0 };
    let floor = screen.bottom() - reserve;
    let area = egui::Area::new(egui::Id::new("dock")).anchor(Align2::LEFT_TOP, [10.0, 10.0]).movable(false).show(ctx, |ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        egui::Frame::window(ui.style()).show(ui, |ui| {
            ui.set_max_width(DOCK_WIDTH);
            ui.label(RichText::new(tier_line(game)).small().color(DIM));
            // The second chapter opens with the first job done, and is not named before.
            let next = game.next_unsolved();
            for chapter in (0..CHAPTERS).filter(|&c| c == HELM || game.unlocked(c * PER_CHAPTER)) {
                chapter_goal(ui, game, chapter, next.is_some_and(|n| place_of(n).0 == chapter));
            }
            if next.is_none() {
                ui.label(RichText::new("Inspect the skiff on the quay.").color(GOOD));
            }
            if let Some(problem) = &game.save_problem {
                ui.colored_label(BAD, problem);
            }
        });

        egui::Frame::window(ui.style()).show(ui, |ui| {
            ui.set_width(if ui_state.notebook_open { DOCK_WIDTH } else { DOCK_HEADER_WIDTH });
            if dock_header(ui, "Notebook", "N", ui_state.notebook_open, None) {
                ui_state.notebook_open = !ui_state.notebook_open;
                if !ui_state.notebook_open {
                    clear_rename(ui_state);
                }
            }
            if ui_state.notebook_open {
                ui.separator();
                let room = (floor - ui.cursor().top() - 20.0).max(70.0);
                // An area's contents are capped at its size the frame before; give the body its room.
                ui.allocate_ui(egui::vec2(ui.available_width(), room), |ui| notebook_body(ui, game, ui_state, ruler, meter, room));
            }
        });
    });
    ui_state.dock_bottom = area.response.rect.bottom();
    record_rect(ui_state, area.response.rect);
    handbook_panel(ctx, game, ui_state);
}

/// The handbook, at its place beside the dock's column. Reduced, it is only its header; expanded, it
/// runs down from there to the hints.
fn handbook_panel(ctx: &egui::Context, game: &mut Game, ui_state: &mut Ui) {
    let screen = ctx.content_rect();
    let left = HANDBOOK_LEFT;
    let area = egui::Area::new(egui::Id::new("handbook")).anchor(Align2::LEFT_TOP, [left, 10.0]).movable(false).show(ctx, |ui| {
        egui::Frame::window(ui.style()).show(ui, |ui| {
            ui.set_width(if ui_state.handbook_open { HANDBOOK_WIDTH } else { DOCK_HEADER_WIDTH });
            let unread = ui_state.unread_pages.len();
            let badge = (unread > 0).then(|| format!("{unread} new"));
            if dock_header(ui, "Handbook", "H", ui_state.handbook_open, badge) {
                ui_state.handbook_open = !ui_state.handbook_open;
                if ui_state.handbook_open {
                    ui_state.handbook_focus = ui_state.unread_pages.last().cloned();
                }
            }
            if ui_state.handbook_open {
                ui.separator();
                let room = (screen.bottom() - HANDBOOK_BOTTOM_RESERVE - ui.cursor().top()).max(120.0);
                // An area's contents are capped at its size the frame before, which was only the
                // header when the handbook was just opened; give the body the room it has.
                ui.allocate_ui(egui::vec2(ui.available_width(), room), |ui| crate::handbook::body(ui, game, ui_state, room));
            }
        });
    });
    record_rect(ui_state, area.response.rect);
}

/// A dock panel's header: an arrow, the title, an optional badge, and the key that toggles it. The
/// whole row is a button. Returns whether it was clicked.
pub(crate) fn dock_header(ui: &mut egui::Ui, title: &str, key: &str, open: bool, badge: Option<String>) -> bool {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 20.0), egui::Sense::click());
    let hovered = response.hovered();
    let text = if hovered { Color32::WHITE } else { ui.visuals().strong_text_color() };
    let painter = ui.painter();
    // The arrow: right when reduced, down when expanded.
    let c = egui::pos2(rect.left() + 6.0, rect.center().y);
    let arrow = if open {
        vec![c + egui::vec2(-5.0, -3.0), c + egui::vec2(5.0, -3.0), c + egui::vec2(0.0, 4.0)]
    } else {
        vec![c + egui::vec2(-3.0, -5.0), c + egui::vec2(4.0, 0.0), c + egui::vec2(-3.0, 5.0)]
    };
    painter.add(egui::Shape::convex_polygon(arrow, text, egui::Stroke::NONE));
    let title_rect = painter.text(egui::pos2(rect.left() + 18.0, rect.center().y), Align2::LEFT_CENTER, title, egui::FontId::proportional(14.0), text);
    if let Some(badge) = badge {
        painter.text(egui::pos2(title_rect.right() + 8.0, rect.center().y), Align2::LEFT_CENTER, format!("· {badge}"), egui::FontId::proportional(13.0), GOOD);
    }
    // The key, as a small keycap at the right.
    let cap = egui::Rect::from_center_size(egui::pos2(rect.right() - 10.0, rect.center().y), egui::vec2(18.0, 18.0));
    painter.rect_stroke(cap, 3.0, egui::Stroke::new(1.0, DIM), egui::StrokeKind::Inside);
    painter.text(cap.center(), Align2::CENTER_CENTER, key, egui::FontId::monospace(12.0), DIM);
    let verb = if open { "Reduce" } else { "Expand" };
    response.on_hover_text(format!("{verb} ({key})")).clicked()
}

fn hints(ctx: &egui::Context, game: &Game, waking: &Waking, ui_state: &mut Ui, ruler: &Ruler, meter: &Meter, carry: &Carry) {
    let prompt = if meter.active {
        Some("Click two contacts for a voltage, or one conductor for a current. V or Esc cancels.".to_string())
    } else if meter.in_use() && !ui_state.at_console() {
        Some("Note the reading, or press V or Esc to close.".to_string())
    } else if ruler.active {
        Some("Click two points to measure. R or Esc cancels.".to_string())
    } else if ruler.in_use() && !ui_state.at_console() {
        Some("Note a reading, or press R or Esc to close.".to_string())
    } else if let Some(line) = crate::carry::hint(carry).filter(|_| !ui_state.at_console()) {
        Some(line)
    } else if ui_state.skiff_open {
        Some("E or Esc: leave skiff".to_string())
    } else if ui_state.near_skiff {
        Some("E: Inspect the skiff".to_string())
    } else if ui_state.beam_open {
        Some("E or Esc: leave console".to_string())
    } else if ui_state.near_beam {
        Some("E: The beam".to_string())
    } else if ui_state.matching_open {
        Some("E or Esc: leave console".to_string())
    } else if ui_state.near_matching {
        Some("E: The matching lamp".to_string())
    } else {
        match (ui_state.near_station, ui_state.station) {
            (_, Some(_)) => Some("E or Esc: leave station".to_string()),
            (Some(near), None) if crate::stations::ready(game, waking, near) => Some(format!("E: {}", game.def(near).title)),
            (Some(near), None) if game.unlocked(near) => Some("Console lighting up…".to_string()),
            (Some(near), None) => {
                let needs: Vec<&str> =
                    game.def(near).requires.iter().filter_map(|id| game.puzzle_with(id)).map(|p| crate::stations::machine_name(game.def(p).kind)).collect();
                Some(format!("Console dark. Finish {} first.", needs.join(" and ")))
            }
            _ => None,
        }
    };
    let unread = (!ui_state.unread_pages.is_empty() && !ui_state.handbook_open).then(|| match ui_state.unread_pages.as_slice() {
        [one] => format!("New handbook page: {} (H)", game.concept(one).map_or(one.as_str(), |c| c.title.as_str())),
        many => format!("{} new handbook pages (H)", many.len()),
    });
    if prompt.is_none() && unread.is_none() {
        return;
    }
    if let Some(resp) = egui::Window::new("hints").title_bar(false).resizable(false).anchor(Align2::CENTER_BOTTOM, [0.0, -10.0]).show(ctx, |ui| {
        if let Some(prompt) = prompt {
            ui.vertical_centered(|ui| ui.label(RichText::new(prompt).strong().color(WARN)));
        }
        if let Some(line) = unread {
            ui.vertical_centered(|ui| ui.label(RichText::new(line).strong().color(GOOD)));
        }
    }) {
        record_rect(ui_state, resp.response.rect);
    }
}

/// Compact `?` toggle in the lower right (and `F1`) that opens a reference card of all controls.
fn controls_help(ctx: &egui::Context, ui_state: &mut Ui, panel_hidden: bool) {
    let x_offset = if ui_state.at_console() && !panel_hidden { -424.0 } else { -10.0 };
    let area = egui::Area::new(egui::Id::new("controls-toggle")).anchor(Align2::RIGHT_BOTTOM, [x_offset, -10.0]).movable(false).show(ctx, |ui| {
        egui::Frame::window(ui.style()).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
            let label = if ui_state.controls_open { "Controls (F1) ×" } else { "?  F1" };
            if ui.add(egui::Button::new(RichText::new(label).small().color(DIM)).frame(false)).on_hover_text("Show or hide controls (F1)").clicked() {
                ui_state.controls_open = !ui_state.controls_open;
            }
        });
    });
    record_rect(ui_state, area.response.rect);

    if !ui_state.controls_open {
        return;
    }
    let mut open = true;
    if let Some(resp) =
        egui::Window::new("Controls").open(&mut open).collapsible(false).resizable(false).anchor(Align2::RIGHT_BOTTOM, [x_offset, -44.0]).show(ctx, |ui| {
            egui::Grid::new("controls-grid").num_columns(2).spacing([14.0, 4.0]).striped(true).show(ui, |ui| {
                for (keys, action) in [
                    ("WASD", "Move"),
                    ("Shift", "Run"),
                    ("Space", "Jump"),
                    ("Mouse / Arrows", "Look around"),
                    ("Scroll", "Zoom"),
                    ("E", "Use or leave a station"),
                    ("F", "Pick up, put down or drop"),
                    ("R", "Measure with the ruler"),
                    ("V", "Read a voltage or a current with the meter"),
                    ("N", "Notebook"),
                    ("H", "Handbook"),
                    ("T", "Vernier"),
                    ("Tab", "Next Vernier line"),
                    ("M", "Mute or unmute audio"),
                    ("Esc", "Close panel or pause menu"),
                    ("F1", "Show or hide controls"),
                ] {
                    ui.label(RichText::new(keys).strong().monospace());
                    ui.label(RichText::new(action).color(DIM));
                    ui.end_row();
                }
            });
        })
    {
        record_rect(ui_state, resp.response.rect);
    }
    if !open {
        ui_state.controls_open = false;
    }
}

/// Floating world-space badge beside a carry placement ghost (quarry drop lip, jack frame height,
/// or beam seat).
fn carry_badge(ctx: &egui::Context, carry: &Carry) {
    let Some((at, text, is_put)) = &carry.badge else { return };
    badge(ctx, "carry-badge", *at, text, if *is_put { Color32::from_rgb(100, 230, 255) } else { WARN });
}

/// A short label above a point of the world, given in viewport pixels.
fn badge(ctx: &egui::Context, id: &str, screen_px: Vec2, text: &str, accent: Color32) {
    let zoom = ctx.zoom_factor();
    let screen = ctx.content_rect();
    let pos = egui::pos2(screen_px.x / zoom, screen_px.y / zoom);
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new(id)));
    let galley = painter.layout_no_wrap(text.to_string(), egui::FontId::proportional(13.0), Color32::from_rgb(240, 246, 255));
    let size = galley.size() + egui::vec2(14.0, 8.0);
    let mut rect = egui::Rect::from_center_size(pos + egui::vec2(0.0, -size.y / 2.0 - 8.0), size);
    rect = rect.translate(egui::vec2(
        (screen.left() + 8.0 - rect.left()).max(0.0) - (rect.right() - screen.right() + 8.0).max(0.0),
        (screen.top() + 8.0 - rect.top()).max(0.0) - (rect.bottom() - screen.bottom() + 8.0).max(0.0),
    ));
    painter.rect_filled(rect, 4.0, Color32::from_rgba_unmultiplied(12, 20, 32, 220));
    painter.rect_stroke(rect, 4.0, egui::Stroke::new(1.2, accent), egui::StrokeKind::Inside);
    painter.galley(rect.min + egui::vec2(7.0, 4.0), galley, Color32::WHITE);
}

/// Inspection panel for the builders' skiff on the north quay: shows which Tier 1 parts are awake
/// and summarizes the completed chapter.
fn skiff_panel(ctx: &egui::Context, game: &Game, ui_state: &mut Ui, session: &mut SessionControl, cues: Option<&mut Messages<crate::audio::Sound>>) {
    if let Some(resp) = egui::Window::new("The builders' skiff")
        .id(egui::Id::new("skiff-inspect"))
        .collapsible(false)
        .resizable(false)
        .default_width(400.0)
        .default_height(ctx.content_rect().height() - 30.0)
        .anchor(Align2::RIGHT_TOP, [-10.0, 10.0])
        .show(ctx, |ui| {
            ui.set_width(400.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(tier_line(game)).small().color(DIM));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Leave (E)").clicked() {
                        ui_state.skiff_open = false;
                    }
                });
            });
            ui.separator();
            egui::ScrollArea::vertical().max_height(ctx.content_rect().height() - 110.0).show(ui, |ui| {
                ui.label("The skiff lies on the builders' slipway, pointed across the strait towards the main hull.");
                ui.add_space(8.0);
                ui.label(RichText::new("Skiff systems").strong());
                ui.add_space(4.0);
                egui::Grid::new("skiff-parts").num_columns(2).spacing([14.0, 4.0]).striped(true).show(ui, |ui| {
                    for (chapter, def) in game.curriculum.chapters.iter().enumerate() {
                        let part = format!("{} ({} {})", def.part, def.id, def.title);
                        if game.chapter_done(chapter) {
                            ui.label(RichText::new(part).strong());
                            ui.label(RichText::new("Awake").strong().color(GOOD));
                        } else {
                            ui.label(RichText::new(part).color(DIM));
                            ui.label(RichText::new("Asleep").color(DIM));
                        }
                        ui.end_row();
                    }
                    for (part, chapter) in [
                        ("Winch and hull stones", "1.3 The Haul"),
                        ("Refired hull stones", "1.4 The Forge"),
                        ("Drive", "1.5 The Lift"),
                        ("Beacon", "1.6 The Beacon"),
                    ] {
                        ui.label(RichText::new(format!("{part} ({chapter})")).color(DIM));
                        ui.label(RichText::new("Asleep").color(DIM));
                        ui.end_row();
                    }
                });
                ui.add_space(6.0);
                ui.label(RichText::new("Once the rest of the skiff wakes in later chapters, it can carry you across the strait.").small().color(DIM));

                ui.add_space(8.0);
                ui.separator();
                ui.label(RichText::new("What you've woken").strong());
                ui.add_space(4.0);
                egui::Grid::new("chapter-recap").num_columns(3).spacing([12.0, 4.0]).striped(true).show(ui, |ui| {
                    for def in game.curriculum.chapters.iter().flat_map(|c| &c.puzzles) {
                        let progress = game.save.progress(&def.id);
                        let (label, colour) = if progress.solved { ("Awake", GOOD) } else { ("Asleep", DIM) };
                        let tests = progress.attempts.len();
                        let word = if tests == 1 { "test" } else { "tests" };
                        ui.label(&def.title);
                        ui.label(RichText::new(label).strong().color(colour));
                        ui.label(RichText::new(format!("{tests} {word}")).small().color(DIM));
                        ui.end_row();
                    }
                });

                ui.add_space(6.0);
                for (name, what) in
                    [("g", "Gravity here"), ("rm", "One metre of dark stone"), ("emf", "The cells with nothing drawing"), ("rc", "The cells' own resistance")]
                {
                    if let Some(entry) = game.save.notebook.get(name) {
                        ui.label(format!("{what}: {}", entry.quantity.display()));
                    }
                }
                let main_pages: Vec<_> =
                    game.curriculum.chapters.iter().flat_map(|c| &c.concepts).filter(|c| !matches!(c.found, physics_core::content::Found::Side(_))).collect();
                let found = main_pages.iter().filter(|c| game.page_found(&c.id)).count();
                let ticked = main_pages.iter().filter(|c| game.quiz_done(&c.id)).count();
                ui.label(
                    RichText::new(format!("Handbook pages: {found} of {} found · {ticked} of {} quizzes ticked", main_pages.len(), main_pages.len()))
                        .color(DIM),
                );
                if crate::beam::woken(game) {
                    ui.label(RichText::new("Off the road: The beam is awake.").color(GOOD));
                }
                if crate::match_lamp::woken(game) {
                    ui.label(RichText::new("Off the road: The matching lamp is awake.").color(GOOD));
                }

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui.button(RichText::new("Keep exploring").strong()).clicked() {
                        ui_state.skiff_open = false;
                    }
                    if ui.button("Main menu").clicked() {
                        crate::audio::emit(cues, crate::audio::Cue::UiClick);
                        ui_state.skiff_open = false;
                        session.pending = Some(SessionAction::ReturnToMenu);
                    }
                });
            });
        })
    {
        record_rect(ui_state, resp.response.rect);
    }
}

fn station_panel(ctx: &egui::Context, game: &mut Game, ui_state: &mut Ui, sim: &mut Sim, ruler: &mut Ruler, meter: &mut Meter, puzzle: usize) {
    let def = game.def(puzzle).clone();
    let instance = game.instance(puzzle);
    let specs = instance.inputs();
    ui_state.drafts[puzzle].resize(specs.len(), String::new());

    if let Some(resp) = egui::Window::new(format!("Station: {}", def.title))
        .id(egui::Id::new("station"))
        .collapsible(false)
        .resizable(false)
        .default_width(400.0)
        // A window with a scroll area is otherwise capped at egui's default window height.
        .default_height(ctx.content_rect().height() - 30.0)
        .anchor(Align2::RIGHT_TOP, [-10.0, 10.0])
        .show(ctx, |ui| {
            ui.set_width(400.0);
            ui.horizontal_wrapped(|ui| {
                if ui.button(RichText::new("Briefing").color(VERNIER)).on_hover_text("Talk through this station with Vernier").clicked() {
                    ui_state.request_briefing = true;
                }
                if def.demo.is_some() {
                    if game.save.demo_watched(&def.id) {
                        if ui
                            .add_enabled(!sim.busy(), egui::Button::new("Replay experiment"))
                            .on_hover_text("Run this station's free conceptual experiment again")
                            .clicked()
                        {
                            sim.request = Some(Request::Demo(puzzle));
                            ui_state.request_replay = true;
                        }
                    } else if ui
                        .add_enabled(!sim.busy(), egui::Button::new(RichText::new("Try it first").color(WARN)))
                        .on_hover_text("Predict what happens and watch this station's free experiment")
                        .clicked()
                    {
                        ui_state.request_experiment = true;
                    }
                }
                let ruler_label = if ruler.in_use() { RichText::new("Ruler (R)").color(VERNIER) } else { RichText::new("Ruler (R)") };
                if ui.add_enabled(!sim.busy(), egui::Button::new(ruler_label)).on_hover_text("Measure distances with the ruler (R)").clicked() {
                    meter.put_away();
                    toggle_ruler(ruler);
                }
                if is_light(def.kind) {
                    let label = if meter.in_use() { RichText::new("Meter (V)").color(VERNIER) } else { RichText::new("Meter (V)") };
                    if ui.add_enabled(!sim.busy(), egui::Button::new(label)).on_hover_text("Read voltages and currents with the meter (V)").clicked() {
                        meter.toggle(ruler);
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Leave (E)").clicked() {
                        ui_state.station = None;
                    }
                });
            });
            ui.separator();
            egui::ScrollArea::vertical().max_height(ctx.content_rect().height() - 110.0).show(ui, |ui| {
                ui.label(RichText::new(&def.task).strong());
                if def.kind == PuzzleKind::Ridge {
                    ui.add_space(4.0);
                    ui.label(RichText::new(format!("Max speed: {}", Quantity::speed(game.layout.v_max).display())).color(DIM));
                }
                if def.kind == PuzzleKind::Chase {
                    ui.add_space(4.0);
                    ui.label(RichText::new(format!("Top speed: {}", Quantity::speed(Ch1Layout::CART_TOP_SPEED).display())).color(DIM));
                }
                if def.kind == PuzzleKind::Channel {
                    ui.add_space(4.0);
                    rating_plate(ui, game);
                }
                if is_light(def.kind) {
                    ui.add_space(4.0);
                    light_plates(ui, game, def.kind);
                }

                ui.add_space(6.0);
                pages_row(ui, game, ui_state, &def);

                if matches!(def.kind, PuzzleKind::Chase | PuzzleKind::Gravity) {
                    ui.add_space(6.0);
                    ui.separator();
                    measure_section(ui, game, sim, puzzle);
                }

                ui.add_space(6.0);
                ui.separator();
                ui.label(RichText::new("Blueprint").strong());
                if def.kind == PuzzleKind::Rail {
                    // The cart's cargo is not a value, but the cart will not run without it.
                    let loaded = game.placed(puzzle) > 0;
                    let built = instance.built(game.placed(puzzle)).unwrap_or_default();
                    ui.horizontal(|ui| {
                        ui.label("Cargo:");
                        ui.label(RichText::new(if loaded { "loaded" } else { "not loaded" }).strong().color(if loaded { GOOD } else { WARN }));
                    });
                    let todo = if loaded { "" } else { " Carry the block onto the cart (F)." };
                    ui.label(RichText::new(format!("    {}.{todo}", capitalise(&built))).small().color(DIM));
                }
                if def.kind == PuzzleKind::Cells {
                    // What stands in the cradle isn't a value, but there's nothing to test without the pack.
                    let cradle = physics_core::first_light::Cradle::from_saved(game.placed(puzzle));
                    ui.horizontal(|ui| {
                        ui.label("Pack:");
                        ui.label(RichText::new(if cradle.pack { "in the cradle" } else { "not in the cradle" }).strong().color(if cradle.pack {
                            GOOD
                        } else {
                            WARN
                        }));
                    });
                    let blocks = cradle.blocks;
                    let tray = format!("    Tray: {blocks} of {MOST_TRAY} blocks of dark stone, 1 m each. Set them with F.");
                    ui.label(RichText::new(tray).small().color(DIM));
                }
                let mut enter_commit = false;
                for (i, spec) in specs.iter().enumerate() {
                    if spec.source == InputSource::Placed {
                        // Built in the world, not typed: the blueprint reads it off what stands there.
                        let placed = game.placed(puzzle);
                        let value = instance.placed_inputs(placed)[spec.key].value;
                        let text = match (spec.key, value) {
                            ("fuse", v) if v <= 0.0 => "none".to_string(),
                            ("bars", v) => format!("{v:.0} of {COPPER_BARS}"),
                            ("runs", v) => format!("{v:.0} of {MOST_RUNS}"),
                            (_, v) => format!("{v:.0} {}", spec.unit),
                        };
                        ui.horizontal(|ui| {
                            ui.label(format!("{}:", spec.label));
                            ui.label(RichText::new(text).strong().color(if value > 0.0 { GOOD } else { WARN }));
                        });
                        let how = match spec.key {
                            "runs" => "Take an end from the reel (F) and fix it to the far post (F).".to_string(),
                            "bars" => "Lay them in the gaps on the stand (F).".to_string(),
                            "fuse" => "Put one in the holder on the stand (F).".to_string(),
                            _ => format!("{placed} block{} (+1 m each). Stack with F outside the console.", if placed == 1 { "" } else { "s" }),
                        };
                        ui.label(RichText::new(format!("    {how}")).small().color(DIM));
                        continue;
                    }
                    let field = ui
                        .horizontal(|ui| {
                            ui.label(format!("{}:", spec.label));
                            ui.add(egui::TextEdit::singleline(&mut ui_state.drafts[puzzle][i]).hint_text(spec.example).desired_width(170.0))
                        })
                        .inner;
                    if field.has_focus() {
                        ui_state.last_input = Some(InputTarget::Blueprint(puzzle, i));
                    }
                    if field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        enter_commit = true;
                    }
                    let text = ui_state.drafts[puzzle][i].trim();
                    if !text.is_empty() {
                        match evaluate(text, &game.save.notebook) {
                            Ok(q) if q.dim == spec.dim => ui.colored_label(GOOD, format!("    = {}", q.display_in(spec.unit))),
                            Ok(q) => ui.colored_label(WARN, format!("    = {}, needs {}", q.display(), spec.dim.describe())),
                            Err(e) => ui.colored_label(BAD, format!("    {e}")),
                        };
                    }
                }
                let hint = match def.kind {
                    PuzzleKind::Rail => Some("Include units (12 m) or notebook names (d1)."),
                    _ if specs.iter().all(|s| s.source == InputSource::Placed) => None,
                    _ => Some("Include units, notebook names, or expressions like sin(30 deg)."),
                };
                if let Some(hint) = hint {
                    ui.label(RichText::new(hint).small().color(DIM));
                }

                let charges = game.charges_left(puzzle);
                let ready = !sim.busy() && charges > 0;
                let all_typed_filled =
                    specs.iter().enumerate().filter(|(_, s)| s.source == InputSource::Typed).all(|(i, _)| !ui_state.drafts[puzzle][i].trim().is_empty());
                if enter_commit && ready && all_typed_filled {
                    sim.request = Some(Request::Commit(puzzle));
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui.add_enabled(ready, egui::Button::new(RichText::new("Commit and test").strong())).clicked() {
                        sim.request = Some(Request::Commit(puzzle));
                    }
                    match (charges, ui_state.recharging[puzzle]) {
                        (0, Some(left)) => ui.colored_label(WARN, format!("Recharging: {:.0} s", left.ceil())),
                        (0, None) => ui.colored_label(WARN, "Recharging"),
                        _ => ui.label(format!("Charges: {charges}/{}", def.charges)),
                    };
                });
                if let Some(refusal) = &ui_state.refusal {
                    ui.colored_label(WARN, format!("Not tested (no charge used). {refusal}"));
                }

                let progress = game.save.progress(&def.id);
                if let Some(outcome) = &ui_state.results[puzzle] {
                    ui.separator();
                    result_section(ui, &instance, outcome, &progress.attempts);
                    if std::mem::take(&mut ui_state.scroll_to_result[puzzle]) {
                        ui.scroll_to_cursor(Some(egui::Align::BOTTOM));
                    }
                }
                if progress.solved {
                    ui.separator();
                    ui.colored_label(GOOD, "Solved.");
                }
                if progress.attempts.len() > 1 {
                    ui.collapsing(format!("All tests ({})", progress.attempts.len()), |ui| {
                        for (n, attempt) in progress.attempts.iter().enumerate() {
                            let values: Vec<String> = attempt.values.iter().map(|v| v.quantity.display_in(&v.unit)).collect();
                            let colour = if attempt.pass { GOOD } else { DIM };
                            ui.colored_label(colour, format!("{}. {}: {}", n + 1, values.join(", "), attempt.headline));
                        }
                    });
                }
            });
        })
    {
        record_rect(ui_state, resp.response.rect);
    }
}

/// The ledge launcher's rating plate: the band its damaged dial turns through, which can be noted
/// like a ruler reading.
fn rating_plate(ui: &mut egui::Ui, game: &mut Game) {
    let (low, high) = (Quantity::speed(game.layout.channel_speed_min), Quantity::speed(game.layout.channel_speed_max));
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(format!("Speed dial: {} to {}", low.display(), high.display())).strong());
        let noted = game.save.notebook.entries.iter().any(|e| e.source == source::PLATE && e.label.contains("ledge launcher"));
        if ui.add_enabled(!noted, egui::Button::new("Note")).on_hover_text("Save as vmin and vmax").clicked() {
            note_plate(game);
        }
    });
}

/// Write the ends of the ledge launcher's speed band into the notebook, as the plate's Note button does.
pub fn note_plate(game: &mut Game) {
    write_plate(game);
    game.persist();
}

/// Write the ends of the ledge launcher's speed band into the notebook, without saving.
pub fn write_plate(game: &mut Game) {
    let (low, high) = (Quantity::speed(game.layout.channel_speed_min), Quantity::speed(game.layout.channel_speed_max));
    game.save.notebook.set("vmin", "lowest speed of the ledge launcher's dial", low, source::PLATE);
    game.save.notebook.set("vmax", "highest speed of the ledge launcher's dial", high, source::PLATE);
}

/// What the plates at chapter 1.2's machines say, and the prints on the ship's cable and fuses: facts for
/// the player to use. The long bar's rated current can be noted like a reading.
fn light_plates(ui: &mut egui::Ui, game: &mut Game, kind: PuzzleKind) {
    let l = game.light.clone();
    let show = |value: f64, dim: Dim| Quantity::new(value, dim).display();
    let (volts, amps, watts) = (|v| show(v, Dim::VOLTAGE), |v| show(v, Dim::CURRENT), |v| show(v, Dim::POWER));
    let line = |ui: &mut egui::Ui, text: String| {
        ui.label(RichText::new(text).strong());
    };
    match kind {
        PuzzleKind::LongBar => {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("Long bar, rated current: {}", amps(l.bar_amps))).strong());
                let noted = game.save.notebook.entries.iter().any(|e| e.label == BAR_PLATE);
                if ui.add_enabled(!noted, egui::Button::new("Note")).on_hover_text("Save as i0").clicked() {
                    note_bar_plate(game);
                }
            });
            ui.label(RichText::new(format!("The pile gives up to {}.", volts(PILE_TOP))).color(DIM));
        }
        PuzzleKind::HarbourLamp => {
            line(ui, format!("Lamp rating: {} and {}", volts(l.lamp_volts), watts(l.lamp_watts)));
            ui.label(RichText::new(format!("The sliding bar is {LAMP_SLIDE} m of dark stone.")).color(DIM));
        }
        PuzzleKind::Break => {
            line(ui, format!("Far post needs: {}, and draws {} there", volts(l.far_volts), amps(l.far_amps)));
            line(ui, format!("Near post, top voltage: {}", volts(l.post_top)));
            line(ui, format!("Cable: copper, two cores of {} mm² each", physics_core::units::sig(l.core, 2)));
            ui.label(RichText::new("In each run, one core carries the current out and the other carries it back.").color(DIM));
        }
        PuzzleKind::Cells => {
            let [small, large] = CELL_LOADS.map(amps);
            line(ui, format!("The test draws {small}, then {large}"));
        }
        PuzzleKind::Stand => {
            line(ui, format!("All three lamps: {}", volts(l.stand_volts)));
            line(ui, format!("Bow lamp: {}. Side lamps: {} each", watts(l.bow_watts), watts(l.side_watts)));
            line(ui, format!("Fuses: {} A", FUSES.map(|f| f.to_string()).join(", ")));
            ui.label(RichText::new(format!("The sliding bar is {STAND_SLIDE} m of dark stone.")).color(DIM));
        }
        _ => {}
    }
}

/// The notebook's label for the long bar's rated current.
const BAR_PLATE: &str = "long bar's rated current";

/// Write the long bar's rated current into the notebook, as its plate's Note button does.
pub fn note_bar_plate(game: &mut Game) {
    let rated = Quantity::new(game.light.bar_amps, Dim::CURRENT);
    game.save.notebook.set("i0", BAR_PLATE, rated, source::PLATE);
    game.persist();
}

/// The station's stopwatch readings (haul track button, or quarry stone drops timed in the world):
/// free, repeatable, and separate from the conceptual "Try it first" demonstration.
fn measure_section(ui: &mut egui::Ui, game: &Game, sim: &mut Sim, puzzle: usize) {
    let kind = game.def(puzzle).kind;
    match kind {
        PuzzleKind::Chase => {
            ui.label(RichText::new("Measure · Stopwatch").strong());
            ui.horizontal(|ui| {
                if ui.add_enabled(!sim.busy(), egui::Button::new(RichText::new("Time the crawler").strong())).clicked() {
                    sim.request = Some(Request::Measure(puzzle));
                }
                ui.label(RichText::new("Free. Times between posts.").small().color(DIM));
            });
            match game.save.notebook.entries.iter().rev().find(|e| e.label == CRAWLER_TIME) {
                Some(time) => ui.label(RichText::new(format!("Post A to post B: {} = {}", time.name, time.quantity.display())).color(GOOD)),
                None => ui.label(RichText::new("No reading yet.").small().color(DIM)),
            };
        }
        PuzzleKind::Gravity => {
            ui.label(RichText::new("Measure · Stopwatch").strong());
            ui.label(RichText::new("Drop a quarry stone off either orange lip (F) to log its fall time.").small().color(DIM));
            let mut any = false;
            for (heading, label) in [("Low step", LOW_DROP_TIME), ("Cliff rim", CLIFF_DROP_TIME)] {
                if let Some(time) = game.save.notebook.entries.iter().rev().find(|e| e.label == label) {
                    ui.label(RichText::new(format!("{heading}: {} = {}", time.name, time.quantity.display())).color(GOOD));
                    any = true;
                }
            }
            if !any {
                ui.label(RichText::new("No drop timed yet.").small().color(DIM));
            }
        }
        _ => {}
    }
}

/// A sentence's first letter in capitals.
fn capitalise(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or(String::new(), |first| first.to_uppercase().chain(chars).collect())
}

/// The handbook pages a station's job uses: a button for each found page, the hint for a locked one.
fn pages_row(ui: &mut egui::Ui, game: &Game, ui_state: &mut Ui, def: &PuzzleDef) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Handbook:").color(DIM));
        for concept in def.concepts.iter().filter_map(|id| game.concept(id)) {
            if game.page_found(&concept.id) {
                let new = ui_state.unread_pages.contains(&concept.id);
                let text = if new { RichText::new(format!("{} · new", concept.title)).color(GOOD) } else { RichText::new(&concept.title) };
                if ui.small_button(text).on_hover_text("Open this page in the handbook").clicked() {
                    ui_state.open_page(&concept.id);
                }
            } else {
                ui.label(RichText::new(format!("{} (not found yet)", concept.title)).small().italics().color(DIM)).on_hover_text(&concept.hint);
            }
        }
    });
}

/// Reconstruct the playback of up to `limit` earlier attempts (excluding the latest one) so 2D
/// result graphs can overlay faint ghost curves from previous tests.
fn past_playbacks(instance: &Instance, attempts: &[Attempt], limit: usize) -> Vec<Playback> {
    if attempts.len() < 2 || limit == 0 {
        return Vec::new();
    }
    let specs = instance.inputs();
    let earlier = &attempts[..attempts.len() - 1];
    let start = earlier.len().saturating_sub(limit);
    earlier[start..]
        .iter()
        .filter_map(|attempt| {
            let mut inputs = Inputs::new();
            for (i, spec) in specs.iter().enumerate() {
                let value = attempt.values.iter().find(|v| v.label == spec.label).or_else(|| attempt.values.get(i))?;
                inputs.insert(spec.key.to_string(), value.quantity);
            }
            instance.evaluate(&inputs).ok().map(|o| o.playback)
        })
        .collect()
}

/// Normalized `[0, 1]` positions `(window_start, window_end, arrival)` for the qualitative gravity
/// shutter-timing diagram. On a miss, positions depend only on which side the counterweight missed
/// (never on the numeric magnitude of `actual_time`).
fn shutter_bar_layout(pass: bool, actual_earlier: bool) -> (f32, f32, f32) {
    if pass {
        (0.38, 0.62, 0.50)
    } else if actual_earlier {
        (0.56, 0.80, 0.26)
    } else {
        (0.20, 0.44, 0.74)
    }
}

/// Qualitative timing bar for Local gravity showing whether the counterweight arrived before,
/// during, or after the shutter's open window.
fn shutter_diagram(ui: &mut egui::Ui, pass: bool, actual_earlier: bool) {
    let (win_a, win_b, arrival) = shutter_bar_layout(pass, actual_earlier);
    let width = ui.available_width().min(400.0);
    let height = 58.0;
    let (response, painter) = ui.allocate_painter(egui::vec2(width, height), egui::Sense::hover());
    let rect = response.rect;
    painter.rect_filled(rect, 3.0, Color32::from_rgb(24, 30, 42));

    let pad = 14.0;
    let bar_y = rect.top() + 26.0;
    let bar_h = 12.0;
    let x_at = |u: f32| rect.left() + pad + u * (rect.width() - 2.0 * pad);

    // Closed stone shutter track.
    let track = egui::Rect::from_min_max(egui::pos2(x_at(0.0), bar_y), egui::pos2(x_at(1.0), bar_y + bar_h));
    painter.rect_filled(track, 3.0, Color32::from_rgb(76, 82, 92));

    // Open shutter window.
    let window = egui::Rect::from_min_max(egui::pos2(x_at(win_a), bar_y), egui::pos2(x_at(win_b), bar_y + bar_h));
    painter.rect_filled(window, 2.0, Color32::from_rgb(70, 175, 195));
    let win_label = if pass {
        "Shutter open"
    } else if actual_earlier {
        "Opened late"
    } else {
        "Opened early"
    };
    painter.text(egui::pos2(window.center().x, rect.top() + 12.0), Align2::CENTER_CENTER, win_label, egui::FontId::proportional(11.0), VERNIER);

    // Counterweight arrival marker.
    let ax = x_at(arrival);
    let colour = if pass { GOOD } else { BAD };
    painter.line_segment([egui::pos2(ax, bar_y - 4.0), egui::pos2(ax, bar_y + bar_h + 4.0)], egui::Stroke::new(2.0, colour));
    painter.circle_filled(egui::pos2(ax, bar_y + bar_h / 2.0), 4.5, colour);
    let arr_label = if pass {
        "Counterweight passed through"
    } else if actual_earlier {
        "Arrived early"
    } else {
        "Arrived late"
    };
    painter.text(egui::pos2(ax, rect.bottom() - 9.0), Align2::CENTER_CENTER, arr_label, egui::FontId::proportional(11.0), colour);

    ui.label(RichText::new("Timing order (not to scale). Cyan: open shutter · Dot: counterweight.").small().color(DIM));
}

fn result_section(ui: &mut egui::Ui, instance: &Instance, outcome: &Outcome, attempts: &[Attempt]) {
    ui.label(RichText::new(&outcome.headline).strong().size(17.0).color(if outcome.pass { GOOD } else { BAD }));
    ui.label(&outcome.detail);
    if !outcome.comparisons.is_empty() {
        let is_drop = matches!(outcome.playback, Playback::Drop { .. });
        egui::Grid::new("comparisons").num_columns(3).striped(true).show(ui, |ui| {
            ui.label("");
            ui.label(RichText::new(if is_drop { "your prediction" } else { "target" }).color(DIM));
            ui.label(RichText::new("observed").color(DIM));
            ui.end_row();
            for row in &outcome.comparisons {
                ui.label(&row.label);
                ui.label(row.expected.display());
                ui.label(row.observed.display());
                ui.end_row();
            }
        });
    }
    if let Playback::Drop { predicted_time, actual_time, .. } = outcome.playback {
        ui.add_space(4.0);
        shutter_diagram(ui, outcome.pass, actual_time < predicted_time);
    }
    if let Playback::Flight { projectile, flight } = &outcome.playback
        && let Some(profile) = instance.profile()
    {
        let past: Vec<_> = past_playbacks(instance, attempts, 2)
            .into_iter()
            .filter_map(|p| match p {
                Playback::Flight { projectile, flight } => Some((projectile, flight)),
                _ => None,
            })
            .collect();
        // Side view: terrain, target, and the path that was flown.
        let layout = instance.helm();
        let (target, half) = match instance.kind {
            PuzzleKind::Channel => (layout.platform_centre, layout.platform_half),
            _ => (layout.pad_centre, layout.pad_half),
        };
        let x_min = -3.0;
        let mut x_max = (target + half + 6.0).max(flight.x + 3.0);
        let (_, _, apex) = projectile.apex();
        let y_min = if instance.kind == PuzzleKind::Channel { -Ch1Layout::WATER_DROP - 1.0 } else { -2.0 };
        let mut y_max = apex.max(layout.ridge_h as f64 * (instance.kind == PuzzleKind::Ridge) as u8 as f64) + 2.0;
        for (p, f) in &past {
            x_max = x_max.max(f.x + 3.0);
            let (_, _, past_apex) = p.apex();
            y_max = y_max.max(past_apex.min(y_max * 1.4) + 1.0);
        }
        x_max = x_max.min(profile.x_end());

        let width = ui.available_width().min(400.0);
        let scale = (width as f64 / (x_max - x_min)).min(170.0 / (y_max - y_min));
        let size = egui::vec2(width, ((y_max - y_min) * scale) as f32);
        let (response, painter) = ui.allocate_painter(size, egui::Sense::hover());
        let rect = response.rect;
        let at = |x: f64, y: f64| egui::pos2(rect.left() + ((x - x_min) * scale) as f32, rect.bottom() - ((y - y_min) * scale) as f32);
        painter.rect_filled(rect, 3.0, Color32::from_rgb(24, 30, 42));

        let ground = Color32::from_rgb(86, 96, 78);
        let launch_height = projectile.y0;
        painter.rect_filled(egui::Rect::from_two_pos(at(x_min, launch_height), at(0.0, y_min)), 0.0, ground);
        for (i, height) in profile.heights.iter().enumerate() {
            let left = profile.x_start + i as f64;
            if left >= x_max {
                break;
            }
            painter.rect_filled(egui::Rect::from_two_pos(at(left, *height), at((left + 1.0).min(x_max), y_min)), 0.0, ground);
        }
        painter.rect_filled(egui::Rect::from_two_pos(at(target - half, 0.0), at(target + half, -0.8)), 0.0, Color32::from_rgb(240, 140, 20));

        let steps = 60;
        for (p, f) in &past {
            let ghost: Vec<egui::Pos2> = (0..=steps)
                .map(|i| {
                    let (x, y) = p.pos(f.t * i as f64 / steps as f64);
                    at(x, y)
                })
                .collect();
            let stroke = Color32::from_rgba_unmultiplied(195, 205, 220, 85);
            painter.add(egui::Shape::line(ghost, egui::Stroke::new(1.3, stroke)));
            painter.circle_filled(at(f.x, f.y), 2.5, stroke);
        }

        let path: Vec<egui::Pos2> = (0..=steps)
            .map(|i| {
                let (x, y) = projectile.pos(flight.t * i as f64 / steps as f64);
                at(x, y)
            })
            .collect();
        painter.add(egui::Shape::line(path, egui::Stroke::new(2.0, Color32::from_rgb(255, 217, 51))));
        let end_colour = if flight.end == FlightEnd::Landed && outcome.pass { GOOD } else { BAD };
        painter.circle_filled(at(flight.x, flight.y), 4.0, end_colour);
        let caption = if past.is_empty() { "Side view, to scale. Orange: target." } else { "Side view, to scale. Orange: target · Faint: earlier tests." };
        ui.label(RichText::new(caption).small().color(DIM));
    }
    if let Playback::Chase { cart_speed, crawler_speed, head_start, t } = outcome.playback {
        let past: Vec<_> = past_playbacks(instance, attempts, 2)
            .into_iter()
            .filter_map(|p| match p {
                Playback::Chase { cart_speed, t, .. } => Some((cart_speed, t)),
                _ => None,
            })
            .collect();
        chase_graph(ui, instance.helm(), cart_speed, crawler_speed, head_start, t, outcome.pass, &past);
    }
}

/// Position along the haul track against time, for the cart and the crawler: two straight lines,
/// since both run at steady speeds, that meet where the cart reached the crawler. The marker is a band.
#[allow(clippy::too_many_arguments)]
fn chase_graph(ui: &mut egui::Ui, layout: &Ch1Layout, cart_speed: f64, crawler_speed: f64, head_start: f64, end: f64, pass: bool, past: &[(f64, f64)]) {
    let x_max = Ch1Layout::HAUL_LENGTH as f64 + 1.0;
    let max_past_t = past.iter().map(|&(_, t)| t).fold(end, f64::max).min(end * 1.6);
    let t_max = max_past_t * 1.08 + 0.5;
    let width = ui.available_width().min(400.0);
    let height = 170.0;
    let (response, painter) = ui.allocate_painter(egui::vec2(width, height), egui::Sense::hover());
    let rect = response.rect.shrink2(egui::vec2(6.0, 6.0));
    let at = |t: f64, x: f64| egui::pos2(rect.left() + (t / t_max) as f32 * rect.width(), rect.bottom() - (x / x_max) as f32 * rect.height());
    painter.rect_filled(response.rect, 3.0, Color32::from_rgb(24, 30, 42));
    let axis = egui::Stroke::new(1.0, Color32::from_rgb(90, 100, 120));
    painter.line_segment([at(0.0, 0.0), at(t_max, 0.0)], axis);
    painter.line_segment([at(0.0, 0.0), at(0.0, x_max)], axis);
    let (m, half) = (layout.transfer_at as f64, Ch1Layout::TRANSFER_HALF);
    painter.rect_filled(egui::Rect::from_two_pos(at(0.0, m - half), at(t_max, m + half)), 0.0, Color32::from_rgba_unmultiplied(240, 140, 20, 90));
    for &(prev_speed, prev_end) in past {
        let clipped = prev_end.min(t_max);
        let ghost = Color32::from_rgba_unmultiplied(255, 145, 125, 85);
        painter.line_segment([at(0.0, 0.0), at(clipped, prev_speed * clipped)], egui::Stroke::new(1.3, ghost));
        if prev_end <= t_max {
            painter.circle_filled(at(prev_end, prev_speed * prev_end), 2.5, ghost);
        }
    }
    let crawler = Color32::from_rgb(235, 200, 56);
    let cart = Color32::from_rgb(255, 120, 100);
    painter.line_segment([at(0.0, head_start), at(end, head_start + crawler_speed * end)], egui::Stroke::new(2.0, crawler));
    painter.line_segment([at(0.0, 0.0), at(end, cart_speed * end)], egui::Stroke::new(2.0, cart));
    painter.circle_filled(at(end, cart_speed * end), 4.0, if pass { GOOD } else { BAD });
    let caption = if past.is_empty() {
        "Distance vs time. Red: cart · Yellow: crawler · Orange: marker."
    } else {
        "Distance vs time. Red: cart · Yellow: crawler · Orange: marker · Faint: earlier."
    };
    ui.label(RichText::new(caption).small().color(DIM));
}

/// Compact floating label near the hovered pin or block face while the ruler is aiming.
fn ruler_hover_label(ctx: &egui::Context, ruler: &Ruler) {
    let (Some(hover), Some(screen_px)) = (&ruler.hover, ruler.hover_screen) else { return };
    let zoom = ctx.zoom_factor();
    let screen = ctx.content_rect();
    let pos = egui::pos2(screen_px.x / zoom, screen_px.y / zoom);
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("ruler-hover")));
    let title_colour = if hover.snapped { Color32::from_rgb(255, 232, 130) } else { Color32::from_rgb(230, 235, 245) };
    let border_colour = if hover.snapped { WARN } else { Color32::from_rgb(120, 135, 155) };
    let title = painter.layout_no_wrap(hover.label.clone(), egui::FontId::proportional(13.0), title_colour);
    let live = if ruler.first.is_some() && ruler.second.is_none() {
        ruler.preview().map(|m| {
            let line = format!("Horizontal: {}   Vertical: {}", Quantity::metres(m.horizontal as f64).display(), Quantity::metres(m.vertical as f64).display());
            painter.layout_no_wrap(line, egui::FontId::proportional(11.5), Color32::from_rgb(170, 235, 250))
        })
    } else {
        None
    };
    let width = title.size().x.max(live.as_ref().map_or(0.0, |g| g.size().x));
    let height = title.size().y + live.as_ref().map_or(0.0, |g| g.size().y + 2.0);
    let size = egui::vec2(width + 14.0, height + 8.0);
    let mut rect = egui::Rect::from_min_size(pos + egui::vec2(14.0, -size.y - 10.0), size);
    rect = rect.translate(egui::vec2(
        (screen.left() + 8.0 - rect.left()).max(0.0) - (rect.right() - screen.right() + 8.0).max(0.0),
        (screen.top() + 8.0 - rect.top()).max(0.0) - (rect.bottom() - screen.bottom() + 8.0).max(0.0),
    ));
    painter.rect_filled(rect, 4.0, Color32::from_rgba_unmultiplied(12, 20, 32, 220));
    painter.rect_stroke(rect, 4.0, egui::Stroke::new(1.0, border_colour), egui::StrokeKind::Inside);
    painter.galley(rect.min + egui::vec2(7.0, 4.0), title, Color32::WHITE);
    if let Some(live) = live {
        painter.galley(rect.min + egui::vec2(7.0, 4.0 + height - live.size().y), live, Color32::WHITE);
    }
}

fn ruler_panel(ctx: &egui::Context, game: &mut Game, ui_state: &mut Ui, ruler: &mut Ruler) {
    let mut open = true;
    if let Some(resp) =
        egui::Window::new("Ruler").open(&mut open).collapsible(false).resizable(false).anchor(Align2::LEFT_BOTTOM, [10.0, -10.0]).show(ctx, |ui| {
            let hover = ruler.hover.as_ref().map(|h| h.label.as_str());
            match (&ruler.first, &ruler.second) {
                (None, _) => {
                    ui.label("Click the first point.");
                    ui.label(RichText::new(hover.unwrap_or("Yellow pins mark surveyed points.")).color(DIM));
                }
                (Some(first), None) => {
                    ui.label(format!("From: {}", first.label));
                    ui.label(RichText::new(format!("To: {}", hover.unwrap_or("click the second point"))).color(DIM));
                    if let Some(m) = ruler.preview() {
                        ui.separator();
                        egui::Grid::new("ruler-preview").num_columns(2).show(ui, |ui| {
                            for (word, value) in [("Horizontal", m.horizontal), ("Vertical", m.vertical), ("Direct", m.direct)] {
                                ui.label(RichText::new(word).color(DIM));
                                ui.label(RichText::new(Quantity::metres(value as f64).display()).color(Color32::from_rgb(180, 235, 250)));
                                ui.end_row();
                            }
                        });
                        ui.label(RichText::new("Click to lock.").small().color(DIM));
                    }
                }
                (Some(first), Some(second)) => {
                    ui.label(format!("From: {}", first.label));
                    ui.label(format!("To: {}", second.label));
                }
            }
            let (Some(m), Some(first), Some(second)) = (ruler.measurement(), ruler.first.clone(), ruler.second.clone()) else { return };
            ui.separator();
            let between = format!("{} to {}", first.label, second.label);
            let mut saved = None;
            egui::Grid::new("ruler").num_columns(3).show(ui, |ui| {
                for (idx, (word, prefix, value)) in
                    [("Horizontal", "d", m.horizontal), ("Vertical", "h", m.vertical), ("Direct", "s", m.direct)].into_iter().enumerate()
                {
                    ui.label(word);
                    ui.label(RichText::new(Quantity::metres(value as f64).display()).strong());
                    let existing = ruler.noted[idx].as_deref().filter(|name| game.save.notebook.get(name).is_some());
                    if let Some(name) = existing {
                        ui.colored_label(GOOD, format!("Noted as {name}"));
                    } else if ui.button(format!("Note as {prefix}…")).clicked() {
                        saved = Some((idx, prefix, word, value));
                    }
                    ui.end_row();
                }
            });
            if let Some((idx, prefix, word, value)) = saved {
                let label = format!("{} distance, {between}", word.to_lowercase());
                let name = game.save.notebook.add_numbered(prefix, &label, Quantity::metres(value as f64), source::RULER);
                ruler.noted[idx] = Some(name);
                game.persist();
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button("Measure again").clicked() {
                    ruler.start();
                }
                if ui.button("Done").clicked() {
                    ruler.put_away();
                }
            });
            ui.label(RichText::new("R or Esc to close.").small().color(DIM));
        })
    {
        record_rect(ui_state, resp.response.rect);
    }
    if !open {
        ruler.put_away();
    }
}

/// The meter's panel: what to click, then the reading and a button to note it.
fn meter_panel(ctx: &egui::Context, game: &mut Game, ui_state: &mut Ui, meter: &mut Meter) {
    let mut open = true;
    if let Some(resp) =
        egui::Window::new("Meter").open(&mut open).collapsible(false).resizable(false).anchor(Align2::LEFT_BOTTOM, [10.0, -10.0]).show(ctx, |ui| {
            let Some(reading) = meter.reading.clone() else {
                match &meter.first {
                    None => {
                        ui.label("Click two contacts for the voltage between them, or one conductor for the current in it.");
                        ui.label(RichText::new(meter.hover.map_or("The yellow marks show where it can go.", |h| h.label)).color(DIM));
                    }
                    Some(first) => {
                        ui.label(format!("From: {}", first.label));
                        ui.label(RichText::new(format!("To: {}", meter.hover.map_or("click the second contact", |h| h.label))).color(DIM));
                    }
                }
                ui.label(RichText::new("The range for resistance is burned out.").small().color(DIM));
                return;
            };
            match reading.quantity {
                Some(quantity) => {
                    ui.label(capitalise(&reading.what));
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(quantity.display()).strong());
                        let existing = meter.noted.as_deref().filter(|name| game.save.notebook.get(name).is_some());
                        if let Some(name) = existing {
                            ui.colored_label(GOOD, format!("Noted as {name}"));
                        } else if ui.button(format!("Note as {}…", reading.prefix)).clicked() {
                            meter.noted = Some(game.save.notebook.add_numbered(reading.prefix, &reading.what, quantity, source::METER));
                            game.persist();
                        }
                    });
                }
                None => {
                    ui.colored_label(WARN, "Nothing joins those two contacts. Click two that belong to the same machine.");
                }
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button("Measure again").clicked() {
                    meter.start();
                }
                if ui.button("Done").clicked() {
                    meter.put_away();
                }
            });
            ui.label(RichText::new("V or Esc to close.").small().color(DIM));
        })
    {
        record_rect(ui_state, resp.response.rect);
    }
    if !open {
        meter.put_away();
    }
}

/// How many calculator expressions are kept for Up/Down recall.
const MAX_CALC_HISTORY: usize = 30;

fn push_history(history: &mut Vec<String>, entry: &str) {
    let trimmed = entry.trim();
    if trimmed.is_empty() || history.last().map(String::as_str) == Some(trimmed) {
        return;
    }
    history.push(trimmed.to_string());
    if history.len() > MAX_CALC_HISTORY {
        let drop = history.len() - MAX_CALC_HISTORY;
        history.drain(..drop);
    }
}

/// Insert a notebook variable name into the most recently focused blueprint or calculator field.
fn insert_into_target(ui_state: &mut Ui, name: &str) {
    let target = match ui_state.last_input {
        Some(InputTarget::Blueprint(puzzle, idx)) if ui_state.station == Some(puzzle) && idx < ui_state.drafts[puzzle].len() => {
            &mut ui_state.drafts[puzzle][idx]
        }
        _ => {
            ui_state.calc_history_idx = None;
            &mut ui_state.calculator
        }
    };
    if target.chars().last().is_some_and(|c| c.is_alphanumeric() || c == '_') {
        target.push(' ');
    }
    target.push_str(name);
}

/// Whether a notebook entry is relevant to `kind` when the "This station" filter is active.
/// Calibrated constants and calculated values always stay visible.
fn entry_relevant_to_station(entry: &Entry, kind: PuzzleKind) -> bool {
    if matches!(entry.source.as_str(), source::CALIBRATED | source::CALCULATED) {
        return true;
    }
    let label = entry.label.to_ascii_lowercase();
    match kind {
        PuzzleKind::Rail => label.contains("rail"),
        PuzzleKind::Chase => ["haul", "crawler", "transfer", "timing post"].iter().any(|k| label.contains(k)),
        PuzzleKind::Gravity => ["cliff", "quarry", "overhang", "shutter", "landing slab"].iter().any(|k| label.contains(k)),
        PuzzleKind::Channel => ["ledge", "platform", "channel"].iter().any(|k| label.contains(k)),
        PuzzleKind::Ridge => ["tilting", "ridge", "landing circle"].iter().any(|k| label.contains(k)),
        PuzzleKind::LongBar => ["sample", "long bar"].iter().any(|k| label.contains(k)),
        PuzzleKind::HarbourLamp => label.contains("harbour lamp"),
        PuzzleKind::Break => label.contains("the break"),
        PuzzleKind::Cells => ["pack", "tray"].iter().any(|k| label.contains(k)),
        PuzzleKind::Stand => label.contains("stand"),
    }
}

/// Indices into `entries` in display order: calibrated planetary constants (`g`) pinned first,
/// followed by the remaining entries, optionally filtered to the open station.
fn ordered_notebook_indices(entries: &[Entry], filter_kind: Option<PuzzleKind>) -> Vec<usize> {
    let keep = |e: &Entry| filter_kind.is_none_or(|kind| entry_relevant_to_station(e, kind));
    let mut out = Vec::with_capacity(entries.len());
    for (i, entry) in entries.iter().enumerate() {
        if entry.is_pinned() && keep(entry) {
            out.push(i);
        }
    }
    for (i, entry) in entries.iter().enumerate() {
        if !entry.is_pinned() && keep(entry) {
            out.push(i);
        }
    }
    out
}

/// Find a typed blueprint input on the open station whose dimension matches `q`, preferring the
/// most recently focused blueprint field if it matches.
fn matching_blueprint_field(instance: &Instance, q: Quantity, last_input: Option<InputTarget>, puzzle: usize) -> Option<(usize, &'static str)> {
    let specs = instance.inputs();
    if let Some(InputTarget::Blueprint(p, idx)) = last_input
        && p == puzzle
        && let Some(spec) = specs.get(idx)
        && spec.source == InputSource::Typed
        && spec.dim == q.dim
    {
        return Some((idx, spec.label));
    }
    specs.iter().enumerate().find(|(_, s)| s.source == InputSource::Typed && s.dim == q.dim).map(|(idx, s)| (idx, s.label))
}

fn notebook_body(ui: &mut egui::Ui, game: &mut Game, ui_state: &mut Ui, ruler: &mut Ruler, meter: &mut Meter, room: f32) {
    if game.save.notebook.entries.is_empty() {
        ui.label(RichText::new("No readings yet. Use the ruler (R), the meter (V) or the stopwatch.").color(DIM));
    }
    let open_kind = ui_state.station.map(|p| game.def(p).kind);
    let mut filter_height = 0.0;
    if let Some(kind) = open_kind
        && !game.save.notebook.entries.is_empty()
    {
        let total = game.save.notebook.entries.len();
        let shown = ordered_notebook_indices(&game.save.notebook.entries, Some(kind)).len();
        ui.horizontal(|ui| {
            if ui.selectable_label(!ui_state.notebook_station_only, format!("All ({total})")).clicked() {
                ui_state.notebook_station_only = false;
            }
            if ui.selectable_label(ui_state.notebook_station_only, format!("This station ({shown})")).clicked() {
                ui_state.notebook_station_only = true;
            }
        });
        filter_height = 24.0;
    }
    let indices = ordered_notebook_indices(&game.save.notebook.entries, ui_state.notebook_station_only.then_some(open_kind).flatten());
    let mut remove = None;
    let mut insert = None;
    let mut start_rename = None;
    let mut commit_rename: Option<(String, String)> = None;
    let mut cancel_rename = false;
    let mut rename_error: Option<String> = None;
    // The calculator under the entries needs about this much.
    let entries_room = (room - 115.0 - filter_height).max(30.0);
    egui::ScrollArea::vertical().id_salt("notebook-entries").max_height(entries_room).show(ui, |ui| {
        if indices.is_empty() && !game.save.notebook.entries.is_empty() {
            ui.label(RichText::new("No readings for this station yet. Switch to All to see earlier ones.").small().color(DIM));
            return;
        }
        egui::Grid::new("notebook").num_columns(4).striped(true).show(ui, |ui| {
            for idx in indices {
                let entry = &game.save.notebook.entries[idx];
                let pinned = entry.is_pinned();
                let editing = ui_state.renaming_entry.as_ref().is_some_and(|(orig, _)| orig == &entry.name);
                if editing {
                    let (orig, draft) = ui_state.renaming_entry.as_mut().expect("checked above");
                    let edit = ui.add(egui::TextEdit::singleline(draft).desired_width(64.0));
                    if std::mem::take(&mut ui_state.focus_rename) {
                        edit.request_focus();
                    }
                    if edit.changed() {
                        ui_state.rename_submit_error = None;
                    }
                    let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    let esc = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape));
                    ui.label(entry.quantity.display());
                    ui.label(RichText::new(&entry.label).small().color(DIM)).on_hover_text(format!("Source: {}", entry.source));
                    ui.horizontal(|ui| {
                        if ui.small_button("Save").clicked() || enter {
                            commit_rename = Some((orig.clone(), draft.trim().to_string()));
                        }
                        if ui.small_button("Cancel").clicked() || esc {
                            cancel_rename = true;
                        }
                    });
                    if !draft.trim().is_empty() && draft.trim() != orig.as_str() {
                        let candidate = draft.trim();
                        if !valid_name(candidate) {
                            rename_error =
                                Some(format!("'{candidate}' cannot be a notebook name: use letters and digits, starting with a letter, and not a unit."));
                        } else if game.save.notebook.get(candidate).is_some() {
                            rename_error = Some(format!("'{candidate}' is already in the notebook."));
                        }
                    }
                } else {
                    let name_text =
                        if pinned { RichText::new(&entry.name).strong().monospace().color(VERNIER) } else { RichText::new(&entry.name).strong().monospace() };
                    let tip = if pinned {
                        "Planet constant (pinned). Click to insert into the calculator or blueprint."
                    } else {
                        "Click to insert into the calculator or blueprint"
                    };
                    if ui.small_button(name_text).on_hover_text(tip).clicked() {
                        insert = Some(entry.name.clone());
                    }
                    let val_text = if pinned { RichText::new(entry.quantity.display()).color(VERNIER) } else { RichText::new(entry.quantity.display()) };
                    ui.label(val_text);
                    ui.label(RichText::new(&entry.label).small().color(DIM)).on_hover_text(format!("Source: {}", entry.source));
                    ui.horizontal(|ui| {
                        if pinned {
                            ui.label(RichText::new("Pinned").small().color(DIM)).on_hover_text("Calibrated planet constant");
                        } else {
                            if ui.small_button("Rename").on_hover_text("Rename this entry").clicked() {
                                start_rename = Some(entry.name.clone());
                            }
                            if ui.small_button("×").on_hover_text("Remove this entry").clicked() {
                                remove = Some(entry.name.clone());
                            }
                        }
                    });
                }
                ui.end_row();
            }
        });
    });
    if let Some(err) = rename_error.or_else(|| ui_state.rename_submit_error.clone()) {
        ui.colored_label(WARN, err);
    }
    if cancel_rename {
        clear_rename(ui_state);
    } else if let Some((orig, new_name)) = commit_rename {
        if new_name.is_empty() {
            ui_state.rename_submit_error = Some("Enter a notebook name, or cancel.".into());
            ui_state.focus_rename = true;
        } else if new_name == orig {
            clear_rename(ui_state);
        } else if !valid_name(&new_name) {
            ui_state.rename_submit_error =
                Some(format!("'{new_name}' cannot be a notebook name: use letters and digits, starting with a letter, and not a unit."));
            ui_state.focus_rename = true;
        } else if game.save.notebook.get(&new_name).is_some() {
            ui_state.rename_submit_error = Some(format!("'{new_name}' is already in the notebook."));
            ui_state.focus_rename = true;
        } else if game.save.notebook.rename(&orig, &new_name) {
            for slot in ruler.noted.iter_mut().chain([&mut meter.noted]) {
                if slot.as_deref() == Some(orig.as_str()) {
                    *slot = Some(new_name.clone());
                }
            }
            game.persist();
            clear_rename(ui_state);
        }
    } else if let Some(name) = start_rename {
        ui_state.renaming_entry = Some((name.clone(), name));
        ui_state.focus_rename = true;
        ui_state.rename_submit_error = None;
    }
    if let Some(name) = insert {
        insert_into_target(ui_state, &name);
    }
    if let Some(name) = remove {
        if ui_state.renaming_entry.as_ref().is_some_and(|(orig, _)| orig == &name) {
            clear_rename(ui_state);
        }
        game.save.notebook.remove(&name);
        game.persist();
    }

    ui.separator();
    ui.horizontal(|ui| {
        ui.label(RichText::new("Calculator").strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new("Syntax ?").small().color(DIM)).on_hover_text(
                "Operators: +  -  *  /  ^  ( )\nFunctions: sqrt, sin, cos, tan, asin, acos, atan, ln, exp, abs\nAngles and constants: deg, rad, pi\nExample: sqrt(2 * h1 / g)",
            );
        });
    });
    let calc_id = ui.make_persistent_id("notebook-calculator");
    if ui.ctx().memory(|m| m.has_focus(calc_id)) && !ui_state.calc_history.is_empty() {
        let mut recalled = false;
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp)) {
            let next = match ui_state.calc_history_idx {
                None => {
                    ui_state.calc_draft_saved = ui_state.calculator.clone();
                    ui_state.calc_history.len() - 1
                }
                Some(idx) => idx.saturating_sub(1),
            };
            ui_state.calc_history_idx = Some(next);
            ui_state.calculator = ui_state.calc_history[next].clone();
            recalled = true;
        } else if ui_state.calc_history_idx.is_some()
            && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown))
            && let Some(idx) = ui_state.calc_history_idx
        {
            if idx + 1 < ui_state.calc_history.len() {
                let next = idx + 1;
                ui_state.calc_history_idx = Some(next);
                ui_state.calculator = ui_state.calc_history[next].clone();
            } else {
                ui_state.calc_history_idx = None;
                ui_state.calculator = std::mem::take(&mut ui_state.calc_draft_saved);
            }
            recalled = true;
        }
        if recalled && let Some(mut state) = egui::text_edit::TextEditState::load(ui.ctx(), calc_id) {
            let end = egui::text::CCursor::new(ui_state.calculator.chars().count());
            state.cursor.set_char_range(Some(egui::text::CCursorRange::one(end)));
            state.store(ui.ctx(), calc_id);
        }
    }
    let calc_field =
        ui.add(egui::TextEdit::singleline(&mut ui_state.calculator).id(calc_id).hint_text("(t1 + t2) / 2   or   tavg = (t1 + t2) / 2").desired_width(360.0));
    if calc_field.changed() {
        ui_state.calc_history_idx = None;
    }
    if calc_field.has_focus() {
        ui_state.last_input = Some(InputTarget::Calculator);
    }
    let submitted = calc_field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    let text = ui_state.calculator.trim().to_string();
    // "name = expression" keeps the result in the notebook.
    let (name, expression) = match text.split_once('=') {
        Some((name, expression)) => (Some(name.trim().to_string()), expression.trim().to_string()),
        None => (None, text.clone()),
    };
    if !expression.is_empty() {
        match evaluate(&expression, &game.save.notebook) {
            Ok(q) => {
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(GOOD, format!("= {}", q.display()));
                    if q.dim.is_none() {
                        ui.label(RichText::new(format!("(as an angle: {} deg)", sig(q.value.to_degrees(), 4))).small().color(DIM));
                    }
                    if let Some(puzzle) = ui_state.station {
                        let instance = game.instance(puzzle);
                        if let Some((idx, label)) = matching_blueprint_field(&instance, q, ui_state.last_input, puzzle)
                            && ui.small_button(format!("Use in {label}")).on_hover_text("Copy this expression into the station blueprint").clicked()
                        {
                            ui_state.drafts[puzzle].resize(instance.inputs().len(), String::new());
                            ui_state.drafts[puzzle][idx] = expression.clone();
                            push_history(&mut ui_state.calc_history, &text);
                        }
                    }
                });
                match name {
                    Some(name) if game.save.notebook.get(&name).is_some_and(Entry::is_pinned) => {
                        ui.colored_label(WARN, format!("'{name}' is a pinned planet constant and cannot be overwritten."));
                    }
                    Some(name) if valid_name(&name) => {
                        if ui.button(format!("Note as {name}")).clicked() || submitted {
                            game.save.notebook.set(&name, &expression, q, source::CALCULATED);
                            push_history(&mut ui_state.calc_history, &text);
                            game.persist();
                            ui_state.calculator.clear();
                            ui_state.calc_history_idx = None;
                            if submitted {
                                calc_field.request_focus();
                            }
                        }
                    }
                    Some(name) => {
                        ui.colored_label(WARN, format!("'{name}' cannot be a notebook name: use letters and digits, starting with a letter, and not a unit."));
                    }
                    None => {
                        if submitted {
                            push_history(&mut ui_state.calc_history, &text);
                            ui_state.calc_history_idx = None;
                            calc_field.request_focus();
                        }
                        let tip = if ui_state.calc_history.is_empty() {
                            "Save with  name = expr  and Enter."
                        } else {
                            "Save with  name = expr  (Enter). Up/Down for history."
                        };
                        ui.label(RichText::new(tip).small().color(DIM));
                    }
                }
            }
            Err(e) => {
                ui.colored_label(BAD, e.to_string());
            }
        }
    } else if !ui_state.calc_history.is_empty() {
        ui.label(RichText::new("Up/Down for history.").small().color(DIM));
    }
}

/// A notebook name must read as a variable and must not hide a unit or a function.
fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    let starts_well = chars.next().is_some_and(|c| c.is_ascii_alphabetic());
    starts_well && chars.all(|c| c.is_ascii_alphanumeric() || c == '_') && !is_function(name) && (name == "g" || lookup_unit(name).is_none())
}

/// The conversation with Vernier: drawn by the companion inside the panel that grows out of its eye.
pub fn tutor_body(ui: &mut egui::Ui, game: &Game, ui_state: &mut Ui, vernier: &mut Vernier, landmarks: &Landmarks, history: &[String], room: f32) {
    let puzzle = ui_state.focus(game);
    ui.set_width(430.0);
    if !vernier.tutor.is_online() {
        ui.label(RichText::new("Recent lines").strong());
        if history.is_empty() {
            ui.label(RichText::new("Vernier hasn't said anything yet this session.").small().color(DIM));
        } else {
            let log_room = (room - 70.0).max(60.0);
            egui::ScrollArea::vertical().id_salt("vernier-history-offline").max_height(log_room).stick_to_bottom(true).show(ui, |ui| {
                ui.set_width(ui.available_width());
                for line in history {
                    ui.label(RichText::new(line).color(VERNIER));
                    ui.add_space(4.0);
                }
            });
        }
        ui.separator();
        ui.colored_label(WARN, "Vernier's chat is offline.");
        ui.label(RichText::new(vernier.tutor.status()).small().color(DIM));
        ui.label(RichText::new("Add [tutor] to settings.toml for live chat (docs/tutor.md). Handbook (H) works offline.").small().color(DIM));
        return;
    }
    ui.label(RichText::new(format!("Looking at: {} · {}", game.def(puzzle).title, vernier.tutor.status())).small().color(DIM));
    ui.label(RichText::new("Vernier can see this puzzle and explain it, but can't act.").small().color(DIM));
    if !history.is_empty() {
        egui::CollapsingHeader::new(RichText::new(format!("Recent lines ({})", history.len())).small().color(DIM)).id_salt("vernier-history-online").show(
            ui,
            |ui| {
                egui::ScrollArea::vertical().id_salt("vernier-history-scroll").max_height(110.0).stick_to_bottom(true).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    for line in history {
                        ui.label(RichText::new(line).small().color(VERNIER));
                        ui.add_space(2.0);
                    }
                });
            },
        );
    }
    let conversation = &vernier.conversations[puzzle];
    let (mut send, mut stop) = (false, false);
    egui::ScrollArea::vertical().id_salt("vernier-conversation").max_height(room).stick_to_bottom(true).show(ui, |ui| {
        ui.set_width(ui.available_width());
        for turn in &conversation.turns {
            match turn {
                Turn::Player(text) => ui.label(RichText::new(format!("You: {text}")).color(Color32::from_rgb(150, 200, 255))),
                Turn::Tutor(text) => ui.label(text),
                Turn::Problem(text) => ui.colored_label(BAD, text),
            };
            ui.add_space(4.0);
        }
        if let Some(arriving) = conversation.arriving() {
            ui.label(if arriving.is_empty() { "…".to_string() } else { format!("{arriving} …") });
        }
    });
    ui.separator();
    ui.horizontal(|ui| {
        let field = ui.add(egui::TextEdit::singleline(&mut ui_state.chat).hint_text("Ask about the physics").desired_width(330.0));
        let entered = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if conversation.is_waiting() {
            stop = ui.button("Stop").on_hover_text("Stop waiting for this reply").clicked();
        } else {
            send = entered || ui.button("Ask").clicked();
        }
    });
    if stop {
        vernier.conversations[puzzle].cancel();
    }
    if send && !ui_state.chat.trim().is_empty() {
        let text = std::mem::take(&mut ui_state.chat);
        vernier.ask(game, ui_state, landmarks, puzzle, &text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clicking_a_notebook_name_inserts_into_the_focused_field() {
        let mut ui = Ui { station: Some(2), ..Ui::default() };
        ui.drafts[2] = vec!["2 * ".into()];
        ui.last_input = Some(InputTarget::Blueprint(2, 0));
        insert_into_target(&mut ui, "h1");
        assert_eq!(ui.drafts[2][0], "2 * h1");
        // Adjacent identifier gets a separating space.
        insert_into_target(&mut ui, "g");
        assert_eq!(ui.drafts[2][0], "2 * h1 g");
        // Leaving the station falls back to the calculator.
        ui.station = None;
        insert_into_target(&mut ui, "d1");
        assert_eq!(ui.calculator, "d1");
    }

    #[test]
    fn calculator_history_deduplicates_consecutive_entries_and_caps() {
        let mut history = Vec::new();
        push_history(&mut history, "  ");
        assert!(history.is_empty());
        push_history(&mut history, "d1 / t1");
        push_history(&mut history, "d1 / t1");
        assert_eq!(history, ["d1 / t1"]);
        for i in 0..40 {
            push_history(&mut history, &format!("x = {i} m"));
        }
        assert_eq!(history.len(), MAX_CALC_HISTORY);
        assert_eq!(history.last().unwrap(), "x = 39 m");
    }

    #[test]
    fn escape_dismisses_layers_in_order_then_toggles_pause() {
        let mut ui = Ui { station: Some(0), notebook_open: true, handbook_open: true, renaming_entry: Some(("d1".into(), "dist".into())), ..Ui::default() };
        let mut ruler = Ruler::default();
        let mut meter = Meter::default();
        ruler.start();

        // 1. Ruler first.
        handle_escape(&mut ui, &mut ruler, &mut meter);
        assert!(!ruler.in_use());
        assert_eq!(ui.station, Some(0));
        assert!(!ui.paused);

        // 2. Open console next.
        handle_escape(&mut ui, &mut ruler, &mut meter);
        assert!(!ui.at_console());
        assert!(ui.notebook_open);
        assert!(!ui.paused);

        // 3. Open HUD panels next (and inline rename cleared).
        handle_escape(&mut ui, &mut ruler, &mut meter);
        assert!(!ui.notebook_open && !ui.handbook_open);
        assert!(ui.renaming_entry.is_none());
        assert!(!ui.paused);

        // 4. Pause menu opens once everything else is closed.
        handle_escape(&mut ui, &mut ruler, &mut meter);
        assert!(ui.paused);

        // 5. Esc again resumes.
        handle_escape(&mut ui, &mut ruler, &mut meter);
        assert!(!ui.paused);

        // Esc also closes the skiff inspection panel before pausing.
        ui.skiff_open = true;
        handle_escape(&mut ui, &mut ruler, &mut meter);
        assert!(!ui.skiff_open && !ui.at_console() && !ui.paused);
    }

    #[test]
    fn toggling_ruler_with_r_puts_away_finished_readings() {
        let mut ruler = Ruler::default();
        toggle_ruler(&mut ruler);
        assert!(ruler.active && ruler.in_use() && !ruler.finished());
        // Pressing R while aiming cancels it.
        toggle_ruler(&mut ruler);
        assert!(!ruler.in_use());
        // Completing a measurement leaves a finished reading on screen; pressing R again puts it away.
        toggle_ruler(&mut ruler);
        let picked = |x: f32| crate::ruler::Picked { point: Vec3::new(x, 0.0, 0.0), label: String::new(), snapped: true };
        ruler.pick(picked(0.0));
        ruler.pick(picked(10.0));
        assert!(ruler.finished() && ruler.in_use());
        toggle_ruler(&mut ruler);
        assert!(!ruler.in_use() && !ruler.finished());
    }

    #[test]
    fn shutter_bar_is_qualitative_and_orders_arrival_against_window() {
        let (a, b, arr) = shutter_bar_layout(true, false);
        assert!(a < arr && arr < b, "pass arrival sits inside window");
        let (a, b, arr) = shutter_bar_layout(false, true);
        assert!(arr < a && a < b, "early arrival sits left of late-opening window");
        let (a, b, arr) = shutter_bar_layout(false, false);
        assert!(a < b && b < arr, "late arrival sits right of early-closing window");
    }

    #[test]
    fn past_playbacks_reconstructs_earlier_attempts_up_to_limit() {
        let layout = Ch1Layout::generate(7);
        let instance = Instance::new(PuzzleKind::Chase, &layout);
        let spec = &instance.inputs()[0];
        let attempt = |speed: f64| Attempt {
            values: vec![physics_core::progress::CommittedValue { label: spec.label.into(), quantity: Quantity::speed(speed), unit: spec.unit.into() }],
            pass: false,
            headline: String::new(),
            detail: String::new(),
        };
        assert!(past_playbacks(&instance, &[attempt(2.5)], 2).is_empty());
        let attempts = vec![attempt(2.5), attempt(3.2), attempt(4.0), attempt(4.6)];
        let past = past_playbacks(&instance, &attempts, 2);
        assert_eq!(past.len(), 2);
        match (&past[0], &past[1]) {
            (Playback::Chase { cart_speed: s1, .. }, Playback::Chase { cart_speed: s2, .. }) => {
                assert_eq!((*s1, *s2), (3.2, 4.0), "keeps the two attempts right before the latest one");
            }
            other => panic!("expected chase playbacks, got {other:?}"),
        }
    }

    #[test]
    fn notebook_pins_calibrated_constants_and_filters_by_station() {
        let entries = vec![
            Entry {
                name: "d1".into(),
                label: "horizontal distance, Rail cart: starting point to Rail marker: centre".into(),
                quantity: Quantity::metres(12.0),
                source: source::RULER.into(),
            },
            Entry { name: "t1".into(), label: "cliff rim: fall time".into(), quantity: Quantity::seconds(1.4), source: source::STOPWATCH.into() },
            Entry { name: "g".into(), label: "planet gravity".into(), quantity: Quantity::acceleration(11.0), source: source::CALIBRATED.into() },
            Entry {
                name: "vmin".into(),
                label: "lowest speed of the ledge launcher's dial".into(),
                quantity: Quantity::speed(10.0),
                source: source::PLATE.into(),
            },
            Entry { name: "v".into(), label: "sqrt(2 * h1 / g)".into(), quantity: Quantity::speed(12.0), source: source::CALCULATED.into() },
        ];
        // Unfiltered: calibrated constant `g` is pinned first, preserving relative order of the rest.
        assert_eq!(ordered_notebook_indices(&entries, None), vec![2, 0, 1, 3, 4]);
        // Filtered to Channel: keeps calibrated `g`, plate `vmin`, and calculated `v`, hiding rail & cliff readings.
        assert_eq!(ordered_notebook_indices(&entries, Some(PuzzleKind::Channel)), vec![2, 3, 4]);
        // Filtered to Gravity: keeps calibrated `g`, cliff drop `t1`, and calculated `v`.
        assert_eq!(ordered_notebook_indices(&entries, Some(PuzzleKind::Gravity)), vec![2, 1, 4]);
    }

    #[test]
    fn calculator_matches_typed_blueprint_fields_by_dimension() {
        let layout = Ch1Layout::generate(7);
        // Channel has [Placed(Length), Typed(Speed)]: length should NOT match the placed slot.
        let channel = Instance::new(PuzzleKind::Channel, &layout);
        assert_eq!(matching_blueprint_field(&channel, Quantity::metres(4.0), None, 3), None);
        assert_eq!(matching_blueprint_field(&channel, Quantity::speed(12.0), None, 3), Some((1, "Launch speed")));

        // Ridge has [Typed(Angle/None), Typed(Speed)]: both match their respective dimensions.
        let ridge = Instance::new(PuzzleKind::Ridge, &layout);
        assert_eq!(matching_blueprint_field(&ridge, Quantity::number(0.8), None, 4), Some((0, "Launch angle")));
        assert_eq!(matching_blueprint_field(&ridge, Quantity::speed(20.0), None, 4), Some((1, "Launch speed")));
        assert_eq!(matching_blueprint_field(&ridge, Quantity::seconds(2.0), None, 4), None);
    }
}
