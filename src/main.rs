use crate::world::Game;
use macroquad::prelude::*;

// Игрок
mod player;

// Мир
mod world;

// Интерфейс
mod ui;

// Текстуры
mod assets;

// Пули
mod bullets;

// Оружие
mod weapons;

// NPC
mod enemy;

// Тайл карта
mod tilemap;

mod entity;

// Кровь
mod blood;

mod audio;

#[cfg(target_arch = "wasm32")]
mod web_audio;

mod effects;

mod time;

mod input;

mod camera;

mod display;

mod logs;

mod level;

mod lighting;

mod scene;

mod dialogue;

mod config;

mod sprites;

mod animation;

fn window_conf() -> Conf {
    Conf {
        window_title: "DS".to_string(),
        platform: miniquad::conf::Platform {
            linux_backend: miniquad::conf::LinuxBackend::WaylandWithX11Fallback,
            ..Default::default()
        },
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new().await;

    show_mouse(false);

    set_fullscreen(game.ui_manager.fullscreen);

    // Главный игровой цикл
    loop {
        game.update();

        game.draw();

        next_frame().await;
    }
}
