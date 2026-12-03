//! Top-level game: owns the active screen state, configuration and assets.

use crate::assets::AssetManager;
use crate::data::config::{load_config, GameConfig};
use crate::state::{GameState, StateTransition};

mod capture;
mod capture_seeds;

pub struct Game {
    pub state: GameState,
    pub config: GameConfig,
    pub assets: AssetManager,
    capture_resident_gallery: bool,
}

impl Game {
    pub async fn new() -> Self {
        let mut assets = AssetManager::new();
        assets.load_assets().await;

        let mut config = load_config();
        crate::release_mode::apply_config(&mut config);

        Self {
            state: GameState::Menu(Box::default()),
            config,
            assets,
            capture_resident_gallery: false,
        }
    }

    pub fn update(&mut self) {
        if self.capture_resident_gallery {
            return;
        }
        macroquad_toolkit::menu::set_in_game(matches!(self.state, GameState::Gameplay(_)));
        let transition = match &mut self.state {
            GameState::Menu(s) => s.update(&self.config),
            GameState::Gameplay(s) => s.update(&self.assets),
        };

        if let Some(t) = transition {
            self.transition(t);
        }
    }

    pub fn draw(&mut self) {
        if self.capture_resident_gallery {
            crate::ui::draw_resident_sprite_gallery(&self.assets);
            return;
        }
        match &mut self.state {
            GameState::Menu(s) => s.draw(&self.assets),
            GameState::Gameplay(s) => s.draw(&self.assets),
        }
    }

    /// React to the shared Escape menu.
    pub fn handle_menu(&mut self, event: macroquad_toolkit::menu::MenuEvent) {
        use macroquad_toolkit::menu::MenuEvent;
        match event {
            MenuEvent::ExitToMenu => self.transition(StateTransition::ToMenu),
            MenuEvent::SettingsApplied(settings) => {
                if let GameState::Gameplay(state) = &mut self.state {
                    state.apply_settings(&settings);
                }
            }
            MenuEvent::Action(id) => {
                let GameState::Gameplay(state) = &mut self.state else {
                    return;
                };
                if let Some(next) = state.pause_action(id) {
                    self.transition(next);
                }
            }
        }
    }

    fn transition(&mut self, transition: StateTransition) {
        self.state = match transition {
            StateTransition::ToMenu => GameState::Menu(Box::default()),
            StateTransition::ToGameplay(mut s) => {
                s.apply_settings(&macroquad_toolkit::menu::settings());
                GameState::Gameplay(s)
            }
        };
    }
}
