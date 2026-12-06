use crate::display::Display;
use crate::scene::Scene;
use macroquad::prelude::*;

pub const LOCK_RADIUS: f32 = 100.0;

pub struct VirtualCursor {
    pub world_pos: Vec2,
    pub locked_enemy_idx: Option<usize>,
}

impl VirtualCursor {
    pub fn new() -> Self {
        Self {
            world_pos: Vec2::ZERO,
            locked_enemy_idx: None,
        }
    }

    pub fn update(&mut self, scene: &Scene, input: &GameInput) {
        if scene.player.char.is_dead {
            self.reset(input.raw_aim_world_pos);
            return;
        }

        if let Some(idx) = self.locked_enemy_idx {
            if idx >= scene.enemies.len()
                || scene.enemies[idx].char.is_dead
                || scene.enemies[idx].char.knock.is_active()
            {
                self.locked_enemy_idx = None;
            }
        }

        if input.toggle_lock_on {
            if self.locked_enemy_idx.is_some() {
                self.locked_enemy_idx = None;
            } else {
                let mut closest_idx = None;
                let mut min_dist = LOCK_RADIUS;

                for (idx, enemy) in scene.enemies.iter().enumerate() {
                    if !enemy.char.is_dead {
                        let dist = input.raw_aim_world_pos.distance(enemy.char.pos);
                        if dist < min_dist {
                            min_dist = dist;
                            closest_idx = Some(idx);
                        }
                    }
                }
                self.locked_enemy_idx = closest_idx;
            }
        }

        if let Some(idx) = self.locked_enemy_idx {
            self.world_pos = scene.enemies[idx].char.pos;
        } else {
            self.world_pos = input.raw_aim_world_pos;
        }
    }

    pub fn is_locked(&self) -> bool {
        self.locked_enemy_idx.is_some()
    }

    pub fn reset(&mut self, raw_world_pos: Vec2) {
        self.locked_enemy_idx = None;
        self.world_pos = raw_world_pos;
    }
}

#[derive(Default, Debug, Clone, Copy)]
pub struct GameInput {
    pub move_dir: Vec2,
    pub raw_aim_world_pos: Vec2,
    pub aim_world_pos: Vec2,
    pub attack_pressed: bool,
    pub attack_held: bool,
    pub action_pick_drop: bool,
    pub execute_pressed: bool,
    pub toggle_lock_on: bool,
    pub menu_up: bool,
    pub menu_down: bool,
    pub menu_del: bool,
    pub menu_ent: bool,
    pub pause_pressed: bool,
    pub look_around: bool,
    pub restart_pressed: bool,
    pub ability_pressed: bool,
}

pub fn collect_input(camera: &Camera2D, display: &Display, cursor_margin: f32) -> GameInput {
    collect_pc_input(camera, display, cursor_margin)
}

fn collect_pc_input(camera: &Camera2D, display: &Display, cursor_margin: f32) -> GameInput {
    let mut move_dir = Vec2::ZERO;

    if is_key_down(KeyCode::W) {
        move_dir.y -= 1.0;
    }
    if is_key_down(KeyCode::S) {
        move_dir.y += 1.0;
    }
    if is_key_down(KeyCode::A) {
        move_dir.x -= 1.0;
    }
    if is_key_down(KeyCode::D) {
        move_dir.x += 1.0;
    }

    let mouse_screen =
        display.clamp_screen(vec2(mouse_position().0, mouse_position().1), cursor_margin);
    let raw_aim_world_pos = camera.screen_to_world(mouse_screen);

    GameInput {
        move_dir,
        raw_aim_world_pos,
        aim_world_pos: raw_aim_world_pos,
        attack_pressed: is_mouse_button_pressed(MouseButton::Left),
        attack_held: is_mouse_button_down(MouseButton::Left),
        action_pick_drop: is_mouse_button_pressed(MouseButton::Right),
        execute_pressed: is_key_pressed(KeyCode::E),
        toggle_lock_on: is_mouse_button_pressed(MouseButton::Middle),
        menu_up: is_key_pressed(KeyCode::Up),
        menu_down: is_key_pressed(KeyCode::Down),
        menu_del: is_key_pressed(KeyCode::Backspace),
        menu_ent: is_key_pressed(KeyCode::Enter),
        pause_pressed: is_key_pressed(KeyCode::Escape),
        look_around: is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift),
        restart_pressed: is_key_pressed(KeyCode::R),
        ability_pressed: is_key_down(KeyCode::Space),
    }
}
