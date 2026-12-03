//! Entries this game adds to the shared Escape menu (macroquad_toolkit::menu):
//! Save Game, Load Saved Game and the tips toggle.

use crate::save::{load_game, save_game};
use crate::ui::colors;
use macroquad::prelude::*;
use macroquad_toolkit::menu::PauseAction;

use super::gameplay::GameplayState;
use super::StateTransition;

const SAVE: PauseAction = PauseAction {
    id: "save",
    label: "Save Game",
};
const LOAD: PauseAction = PauseAction {
    id: "load",
    label: "Load Saved Game",
};

impl GameplayState {
    /// Keep the menu's entries in step with the tutorial (labels change).
    pub(super) fn sync_pause_actions(&self) {
        let tips = PauseAction {
            id: "tips",
            label: if self.tutorial.active && self.coach_hidden {
                "Show tips"
            } else if self.tutorial.active {
                "Hide tips"
            } else {
                "How to play"
            },
        };
        macroquad_toolkit::menu::set_pause_actions(&[SAVE, LOAD, tips]);
    }

    /// Run a chosen pause entry; loading may replace the whole state.
    pub fn pause_action(&mut self, id: &str) -> Option<StateTransition> {
        let centre = vec2(screen_width() / 2.0, screen_height() / 2.0);
        match id {
            "save" => {
                let (message, color) = if save_game(self).is_ok() {
                    ("Game saved", colors::POSITIVE())
                } else {
                    ("Save failed — please try again", colors::NEGATIVE())
                };
                self.floating_texts.spawn(message, centre, color);
            }
            "load" => match load_game() {
                Ok(state) => return Some(StateTransition::ToGameplay(Box::new(state))),
                Err(error) => {
                    eprintln!("Failed to load game: {error}");
                    self.floating_texts.spawn(
                        "That saved game could not be opened",
                        centre,
                        colors::NEGATIVE(),
                    );
                }
            },
            // Guidance only: tutorial progress and saves are untouched.
            "tips" => {
                if self.tutorial.active {
                    self.coach_hidden = !self.coach_hidden;
                } else {
                    self.help_open = true;
                }
            }
            _ => {}
        }
        None
    }
}
