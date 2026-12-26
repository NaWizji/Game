use macroquad::prelude::*;
use crate::game::{Game, GameState, Upgrade};
use crate::i18n::I18n;
use crate::storage;

const PANEL_BG: Color = Color { r: 0.06, g: 0.08, b: 0.14, a: 0.9 };
const PANEL_BORDER: Color = Color { r: 0.22, g: 0.74, b: 0.97, a: 0.6 };
const BUTTON_BG: Color = Color { r: 0.12, g: 0.16, b: 0.24, a: 0.9 };
const BUTTON_HOVER: Color = Color { r: 0.22, g: 0.74, b: 0.97, a: 0.9 };
const BUTTON_TEXT: Color = WHITE;
const SUPPORT_URL: &str = "https://tipply.pl/@hypeclock";

pub fn draw_main_menu(game: &mut Game, i18n: &mut I18n) {
    let w = screen_width();
    let h = screen_height();
    let cx = w * 0.5;
    let cy = h * 0.5 - 40.0;

    // title
    draw_text_ex(
        i18n.t("title"),
        cx - 200.0,
        cy - 120.0,
        TextParams {
            font_size: 64,
            color: Color { r: 0.22, g: 0.74, b: 0.97, a: 1.0 },
            ..Default::default()
        },
    );
    draw_text_ex(
        "SYNTHWAVE SURVIVAL",
        cx - 160.0,
        cy - 70.0,
        TextParams {
            font_size: 20,
            color: Color { r: 0.92, g: 0.28, b: 0.60, a: 1.0 },
            ..Default::default()
        },
    );

    let buttons = [
        (i18n.t("play"), cx - 100.0, cy + 10.0),
        (i18n.t("language"), cx - 100.0, cy + 70.0),
        (i18n.t("options"), cx - 100.0, cy + 130.0),
        (i18n.t("support"), cx - 100.0, cy + 190.0),
        (i18n.t("quit"), cx - 100.0, cy + 250.0),
    ];

    for (label, x, y) in buttons.iter() {
        if draw_button(*x, *y, 200.0, 40.0, label) {
            match label.as_str() {
                _ if *label == i18n.t("play") => {
                    game.reset();
                    game.start_wave();
                }
                _ if *label == i18n.t("language") => {
                    i18n.set_lang(i18n.lang.next());
                    save_language(i18n, game);
                }
                _ if *label == i18n.t("options") => {
                    toggle_options(game, i18n);
                }
                _ if *label == i18n.t("support") => {
                    open_support();
                }
                _ if *label == i18n.t("quit") => {
                    std::process::exit(0);
                }
                _ => {}
            }
        }
    }

    // language hint
    draw_text_ex(
        &format!("{}: {}", i18n.t("language"), i18n.lang.name()),
        cx - 100.0,
        cy + 310.0,
        TextParams { font_size: 18, color: Color { r: 0.8, g: 0.8, b: 0.8, a: 1.0 }, ..Default::default() },
    );
}

pub fn draw_pause_menu(game: &mut Game, i18n: &mut I18n) {
    let w = screen_width();
    let h = screen_height();
    let cx = w * 0.5;
    let cy = h * 0.5 - 20.0;

    draw_text_ex(
        i18n.t("paused"),
        cx - 80.0,
        cy - 100.0,
        TextParams { font_size: 48, color: WHITE, ..Default::default() },
    );

    let buttons = [
        (i18n.t("resume"), cx - 100.0, cy + 10.0),
        (i18n.t("restart"), cx - 100.0, cy + 70.0),
        (i18n.t("options"), cx - 100.0, cy + 130.0),
        (i18n.t("language"), cx - 100.0, cy + 190.0),
        (i18n.t("support"), cx - 100.0, cy + 250.0),
        (i18n.t("main_menu"), cx - 100.0, cy + 310.0),
    ];

    for (label, x, y) in buttons.iter() {
        if draw_button(*x, *y, 200.0, 40.0, label) {
            match label.as_str() {
                _ if *label == i18n.t("resume") => game.state = GameState::Playing,
                _ if *label == i18n.t("restart") => {
                    game.reset();
                    game.start_wave();
                }
                _ if *label == i18n.t("options") => toggle_options(game, i18n),
                _ if *label == i18n.t("language") => {
                    i18n.set_lang(i18n.lang.next());
                    save_language(i18n, game);
                }
                _ if *label == i18n.t("support") => open_support(),
                _ if *label == i18n.t("main_menu") => game.state = GameState::MainMenu,
                _ => {}
            }
        }
    }
}

pub fn draw_game_over(game: &mut Game, i18n: &mut I18n) {
    let w = screen_width();
    let h = screen_height();
    let cx = w * 0.5;
    let cy = h * 0.5 - 40.0;

    let is_high = game.score > 0 && game.score == game.high_score;

    draw_text_ex(
        i18n.t("game_over"),
        cx - 110.0,
        cy - 120.0,
        TextParams { font_size: 56, color: Color { r: 1.0, g: 0.2, b: 0.2, a: 1.0 }, ..Default::default() },
    );

    draw_text_ex(
        &format!("{}: {}", i18n.t("final_score"), game.score),
        cx - 120.0,
        cy - 40.0,
        TextParams { font_size: 26, color: WHITE, ..Default::default() },
    );

    draw_text_ex(
        &format!("{}: {}", i18n.t("wave_reached"), game.wave),
        cx - 120.0,
        cy - 10.0,
        TextParams { font_size: 22, color: Color { r: 0.22, g: 0.74, b: 0.97, a: 1.0 }, ..Default::default() },
    );

    if is_high {
        draw_text_ex(
            i18n.t("new_high_score"),
            cx - 100.0,
            cy + 20.0,
            TextParams { font_size: 24, color: Color { r: 0.92, g: 0.28, b: 0.60, a: 1.0 }, ..Default::default() },
        );
    }

    let buttons = [
        (i18n.t("play_again"), cx - 100.0, cy + 80.0),
        (i18n.t("support"), cx - 100.0, cy + 140.0),
        (i18n.t("main_menu"), cx - 100.0, cy + 200.0),
    ];

    for (label, x, y) in buttons.iter() {
        if draw_button(*x, *y, 200.0, 40.0, label) {
            match label.as_str() {
                _ if *label == i18n.t("play_again") => {
                    game.reset();
                    game.start_wave();
                }
                _ if *label == i18n.t("support") => open_support(),
                _ if *label == i18n.t("main_menu") => game.state = GameState::MainMenu,
                _ => {}
            }
        }
    }

    // persist high score
    if game.score > 0 {
        let _ = storage::save_save(&storage::SaveData {
            high_score: game.high_score,
            language: i18n.lang.code().to_string(),
        });
    }
}

pub fn draw_level_up(game: &mut Game, i18n: &mut I18n) {
    let w = screen_width();
    let h = screen_height();
    let cx = w * 0.5;
    let cy = h * 0.5 - 20.0;

    draw_text_ex(
        i18n.t("level_up"),
        cx - 80.0,
        cy - 120.0,
        TextParams { font_size: 48, color: Color { r: 0.92, g: 0.28, b: 0.60, a: 1.0 }, ..Default::default() },
    );
    draw_text_ex(
        i18n.t("choose_upgrade"),
        cx - 130.0,
        cy - 70.0,
        TextParams { font_size: 22, color: WHITE, ..Default::default() },
    );

    let card_w = 220.0;
    let card_h = 90.0;
    let gap = 40.0;
    let total_w = card_w * 3.0 + gap * 2.0;
    let start_x = cx - total_w * 0.5;

    let labels = [
        upgrade_label(i18n, game.level_up_options[0]),
        upgrade_label(i18n, game.level_up_options[1]),
        upgrade_label(i18n, game.level_up_options[2]),
    ];

    for i in 0..3 {
        let x = start_x + i as f32 * (card_w + gap);
        let y = cy;
        let (mx, my) = mouse_position();
        let hovered = mx >= x && mx <= x + card_w && my >= y && my <= y + card_h;

        draw_rectangle(x, y, card_w, card_h, PANEL_BG);
        draw_rectangle_lines(x, y, card_w, card_h, 2.0, if hovered { BUTTON_HOVER } else { PANEL_BORDER });

        draw_text_ex(
            &labels[i],
            x + 15.0,
            y + 30.0,
            TextParams { font_size: 20, color: WHITE, ..Default::default() },
        );

        if hovered && is_mouse_button_pressed(MouseButton::Left) {
            game.apply_upgrade(game.level_up_options[i]);
        }
    }

    draw_text_ex(
        "Click a card to upgrade",
        cx - 110.0,
        cy + card_h + 30.0,
        TextParams { font_size: 18, color: Color { r: 0.8, g: 0.8, b: 0.8, a: 1.0 }, ..Default::default() },
    );
}

fn upgrade_label(i18n: &I18n, up: Upgrade) -> &'static str {
    match up {
        Upgrade::BladeDamage => i18n.t("blade_damage"),
        Upgrade::AttackSpeed => i18n.t("attack_speed"),
        Upgrade::DashCooldown => i18n.t("dash_cooldown"),
        Upgrade::MaxHp => i18n.t("max_hp"),
        Upgrade::MoveSpeed => i18n.t("move_speed"),
        Upgrade::MagnetRange => i18n.t("magnet_range"),
    }
}

fn draw_button(x: f32, y: f32, w: f32, h: f32, label: &str) -> bool {
    let (mx, my) = mouse_position();
    let hovered = mx >= x && mx <= x + w && my >= y && my <= y + h;

    draw_rectangle(x, y, w, h, if hovered { BUTTON_HOVER } else { BUTTON_BG });
    draw_rectangle_lines(x, y, w, h, 1.5, PANEL_BORDER);

    // center text roughly
    let text_w = measure_text(label, None, 20, 1.0).width;
    draw_text_ex(
        label,
        x + (w - text_w) * 0.5,
        y + h * 0.62,
        TextParams { font_size: 20, color: BUTTON_TEXT, ..Default::default() },
    );

    hovered && is_mouse_button_pressed(MouseButton::Left)
}

fn toggle_options(_game: &mut Game, i18n: &mut I18n) {
    // Cycle language as a simple options demo; volume/shake toggles live in settings hints.
    i18n.set_lang(i18n.lang.next());
    // save handled by caller if needed
}

fn save_language(i18n: &I18n, game: &Game) {
    let _ = storage::save_save(&storage::SaveData {
        high_score: game.high_score,
        language: i18n.lang.code().to_string(),
    });
}

fn open_support() {
    if let Err(e) = open::that(SUPPORT_URL) {
        eprintln!("Failed to open support URL: {}", e);
    }
}
