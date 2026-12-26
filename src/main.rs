use macroquad::prelude::*;
use crate::game::{Game, GameState};

mod game;
mod ui;
mod i18n;
mod storage;

const WINDOW_TITLE: &str = "Synthwave Survival";

fn conf() -> Conf {
    Conf {
        window_title: WINDOW_TITLE.to_owned(),
        window_width: 1280,
        window_height: 720,
        fullscreen: false,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main]
async fn main() {
    let save = storage::load_save().unwrap_or_default();
    let mut i18n = i18n::I18n::new(storage::lang_from_string(&save.language));
    let mut game = game::Game::new();
    game.high_score = save.high_score;

    loop {
        if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P) {
            match game.state {
                GameState::Playing => game.state = GameState::Paused,
                GameState::Paused => game.state = GameState::Playing,
                GameState::GameOver => game.state = GameState::MainMenu,
                _ => {}
            }
        }

        clear_background(Color {
            r: 15.0 / 255.0,
            g: 23.0 / 255.0,
            b: 42.0 / 255.0,
            a: 1.0,
        });

        match game.state {
            GameState::MainMenu => {
                ui::draw_main_menu(&mut game, &mut i18n);
            }
            GameState::Playing => {
                game.update();
                game.draw(&i18n);
            }
            GameState::Paused => {
                ui::draw_pause_menu(&mut game, &mut i18n);
            }
            GameState::GameOver => {
                ui::draw_game_over(&mut game, &mut i18n);
            }
            GameState::LevelUp => {
                ui::draw_level_up(&mut game, &mut i18n);
            }
        }

        next_frame().await;
    }
}