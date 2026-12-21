//! The one-way bridge to the tutor.
//!
//! The game copies a snapshot of the current puzzle into the tutor crate and shows the text that
//! comes back. Nothing the tutor returns is interpreted: it cannot change the game.

use crate::companion::Landmarks;
use crate::state::{BuildWorld, Game, PUZZLES, Ui};
use bevy::prelude::*;
use std::path::PathBuf;
use tutor::{Conversation, Tutor, TutorContext};

#[derive(Resource)]
pub struct Vernier {
    pub tutor: Tutor,
    /// One conversation per puzzle, so advice about one does not leak into another.
    pub conversations: [Conversation; PUZZLES],
}

impl Vernier {
    /// Send the player's message about `puzzle`, with a fresh snapshot of its state and the names of
    /// the places Vernier can point at.
    pub fn ask(&mut self, game: &Game, ui: &Ui, landmarks: &Landmarks, puzzle: usize, text: &str) -> bool {
        let mut context = TutorContext::build(game.chapter_of(puzzle), game.def(puzzle), &game.instance(puzzle), &game.save, &ui.drafts[puzzle]);
        context.landmarks = landmarks.names();
        context.tier_goal = game.curriculum.tier.goal.clone();
        self.conversations[puzzle].ask(&self.tutor, &context, text)
    }
}

pub struct TutorPlugin;

impl Plugin for TutorPlugin {
    fn build(&self, app: &mut App) {
        // `GAME_SETTINGS` overrides where the settings file is looked for.
        let path = PathBuf::from(std::env::var("GAME_SETTINGS").unwrap_or_else(|_| "settings.toml".into()));
        app.insert_resource(Vernier { tutor: Tutor::from_settings_file(&path), conversations: Default::default() })
            .add_systems(BuildWorld, reset)
            .add_systems(Update, poll);
    }
}

fn reset(mut vernier: ResMut<Vernier>) {
    for conversation in &mut vernier.conversations {
        conversation.cancel();
    }
    vernier.conversations = Default::default();
}

fn poll(mut vernier: ResMut<Vernier>) {
    // Only mark the resource changed when text actually arrived.
    if vernier.conversations.iter().any(Conversation::is_waiting) {
        for conversation in &mut vernier.conversations {
            conversation.poll();
        }
    }
}
