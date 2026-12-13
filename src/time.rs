use crate::assets::Assets;
use crate::config::TIME_SLOW_FACTOR;
use crate::entity::Char;
use macroquad::prelude::*;

const RIPPLE_CONFIG: [(f32, f32); 3] = [(340.0, 0.45), (520.0, 0.65), (720.0, 0.9)];

const RIPPLE_COLOR: Color = Color::new(0.68, 0.88, 1.0, 1.0);

const GHOST_COLOR: Color = Color::new(0.65, 0.85, 1.0, 1.0);
const GHOST_ALPHA: f32 = 0.35;
const GHOST_LIFE: f32 = 0.65;
const GHOST_SPAWN_INTERVAL: f32 = 0.04;
const MAX_GHOSTS: usize = 30;

pub struct TimeManager {
    pub real_dt: f32,
    pub game_dt: f32,
    pub time_slowed: bool,
    ripples: Vec<Ripple>,
    ghosts: Vec<Ghost>,
    ghost_timer: f32,
    was_active: bool,
}

impl TimeManager {
    pub fn new() -> Self {
        Self {
            real_dt: 0.0,
            game_dt: 0.0,
            time_slowed: false,
            ripples: Vec::new(),
            ghosts: Vec::new(),
            ghost_timer: 0.0,
            was_active: false,
        }
    }

    pub fn update(&mut self) {
        self.real_dt = get_frame_time().clamp(0.0, 0.06);
        self.game_dt = if self.time_slowed {
            self.real_dt * TIME_SLOW_FACTOR
        } else {
            self.real_dt
        };
    }

    pub fn update_effects(&mut self, player: &Char, intensity: f32) {
        let real_dt = self.real_dt;
        let active = self.time_slowed;

        if active && !self.was_active {
            for (max_radius, duration) in RIPPLE_CONFIG {
                self.ripples.push(Ripple {
                    pos: player.pos,
                    age: 0.0,
                    duration,
                    max_radius,
                });
            }
        }
        self.was_active = active;

        self.ripples.retain_mut(|ripple| ripple.update(real_dt));

        if active && intensity > 0.2 && !player.is_dead {
            self.ghost_timer -= real_dt;
            if self.ghost_timer <= 0.0 {
                self.spawn_ghost(player);
                self.ghost_timer = GHOST_SPAWN_INTERVAL;
            }
        } else {
            self.ghost_timer = 0.0;
        }

        for ghost in &mut self.ghosts {
            ghost.age += real_dt;
        }
        self.ghosts.retain(|ghost| ghost.age < GHOST_LIFE);
    }

    fn spawn_ghost(&mut self, player: &Char) {
        if self.ghosts.len() >= MAX_GHOSTS {
            self.ghosts.remove(0);
        }

        self.ghosts.push(Ghost {
            char: player.clone(),
            age: 0.0,
        });
    }

    pub fn draw_rings(&self) {
        for ripple in &self.ripples {
            ripple.draw();
        }
    }

    pub fn draw_ghosts(&self, assets: &Assets) {
        for ghost in &self.ghosts {
            ghost.draw(assets);
        }
    }

    pub fn restart(&mut self) {
        self.real_dt = 0.0;
        self.game_dt = 0.0;
        self.time_slowed = false;
        self.clear_transients();
    }

    // Убирает следы замедления, привязанные к миру: после смены
    // локации старые круги и силуэты рисовались бы поверх новой карты.
    pub fn clear_transients(&mut self) {
        self.ripples.clear();
        self.ghosts.clear();
        self.ghost_timer = 0.0;
        self.was_active = false;
    }
}

struct Ripple {
    pos: Vec2,
    age: f32,
    duration: f32,
    max_radius: f32,
}

impl Ripple {
    fn update(&mut self, real_dt: f32) -> bool {
        self.age += real_dt;
        self.age < self.duration
    }

    fn draw(&self) {
        let t = (self.age / self.duration).clamp(0.0, 1.0);
        let radius = self.max_radius * (1.0 - (1.0 - t).powi(3));
        let alpha = (1.0 - t) * 0.5;

        draw_circle_lines(
            self.pos.x,
            self.pos.y,
            radius,
            4.0,
            Color::new(RIPPLE_COLOR.r, RIPPLE_COLOR.g, RIPPLE_COLOR.b, alpha),
        );
    }
}

struct Ghost {
    char: Char,
    age: f32,
}

impl Ghost {
    fn draw(&self, assets: &Assets) {
        let alpha = (1.0 - self.age / GHOST_LIFE).clamp(0.0, 1.0) * GHOST_ALPHA;
        let color = Color::new(GHOST_COLOR.r, GHOST_COLOR.g, GHOST_COLOR.b, alpha);

        self.char.draw_char_tinted(&assets.player, color);
    }
}
