use crate::assets::Assets;
use crate::audio::{AudioManager, GameSound};
use crate::bullets::{Bullet, BulletOwner};
use crate::config::*;
use crate::enemy::Enemy;
use crate::entity::*;
use crate::input::GameInput;
use crate::sprites::*;
use crate::tilemap::WorldManager;
use crate::time::TimeManager;
use crate::weapons::{DroppedWeapon, Weapon};
use macroquad::prelude::*;

// Структура игрока
pub struct Player {
    pub char: Char,
    pub ability_charge: f32,
    pub ability_active: bool,
    pub is_executing: bool,
    pub execution_orig_pos: Vec2,
    pub executing_enemy_idx: Option<usize>,
}

impl Player {
    pub fn new() -> Self {
        Self {
            char: Char::new(PLAYER_SPEED, 0.0, Weapon::Fists, Vec2::new(0.0, 0.0)),
            ability_active: false,
            ability_charge: ABILITY_MAX,
            is_executing: false,
            execution_orig_pos: Vec2::ZERO,
            executing_enemy_idx: None,
        }
    }

    pub fn update(
        &mut self,
        input: &GameInput,
        time_manager: &TimeManager,
        audio_manager: &mut AudioManager,
        enemies: &mut Vec<Enemy>,
        dropped_weapons: &mut Vec<DroppedWeapon>,
        world_manager: &WorldManager,
        bullets: &mut Vec<Bullet>,
        last_shot_pos: &mut Option<Vec2>,
    ) {
        if self.char.is_dead {
            return;
        }

        let game_dt = time_manager.game_dt;
        let real_dt = time_manager.real_dt;

        if self.char.update_knock(game_dt, true) {
            return;
        }

        self.handle_ability(input, real_dt);

        self.handle_execute(
            input,
            game_dt,
            audio_manager,
            enemies,
            dropped_weapons,
            world_manager,
        );

        if self.is_executing {
            return;
        }

        self.handle_pickup(input, dropped_weapons);

        self.handle_move(input, game_dt, world_manager);

        self.handle_attack(input, game_dt, audio_manager, bullets, last_shot_pos);
        self.update_rotation(input.aim_world_pos);

        self.char.clamp_to_bounds(world_manager.get_active());
    }

    fn handle_execute(
        &mut self,
        input: &GameInput,
        game_dt: f32,
        audio_manager: &mut AudioManager,
        enemies: &mut Vec<Enemy>,
        dropped_weapons: &mut Vec<DroppedWeapon>,
        world_manager: &WorldManager,
    ) {
        if self.is_executing {
            let animation_finished = self.char.torso_anim.update(game_dt);

            if animation_finished {
                if let Some(idx) = self.executing_enemy_idx {
                    if idx < enemies.len() && !enemies[idx].char.is_dead {
                        match self.char.weapon {
                            Weapon::Knife => audio_manager.play(GameSound::Knife),
                            Weapon::Pipe | Weapon::Fists => audio_manager.play(GameSound::Pipe),
                            _ => {}
                        }

                        // Причина смерти зависит от оружия казни
                        let cause = match self.char.weapon {
                            Weapon::Knife => DeathCause::Knife,
                            _ => DeathCause::Blunt,
                        };
                        enemies[idx].die(dropped_weapons, cause);
                    }
                }

                self.char.pos = self.execution_orig_pos;
                self.is_executing = false;
                self.executing_enemy_idx = None;

                let row = self.char.weapon.anim_info().0;
                self.char.torso_anim.set_state(row, 1, 1.0);
            }
            return;
        }

        if input.execute_pressed && !self.char.is_attacking {
            let can_execute = matches!(
                self.char.weapon,
                Weapon::Fists | Weapon::Pipe | Weapon::Knife
            );

            if !can_execute {
                self.char.drop_weapon(dropped_weapons);
            }

            if let Some(idx) = enemies.iter().position(|enemy| {
                !enemy.char.is_dead
                    && enemy.char.knock.is_active()
                    && self.char.pos.distance(enemy.char.pos) <= ATTACK_RADIUS
                    && world_manager
                        .get_active()
                        .has_line_of_sight(self.char.pos, enemy.char.pos)
            }) {
                self.is_executing = true;
                self.execution_orig_pos = self.char.pos;
                self.executing_enemy_idx = Some(idx);

                self.char.pos = enemies[idx].char.pos;
                self.char.rotation = enemies[idx].char.rotation;

                let (exec_row, exec_frames, exec_fps) = match self.char.weapon {
                    Weapon::Pipe => (EXECUTE_PIPE_ROW, EXECUTE_PIPE_FRAMES, 10.0),
                    Weapon::Knife => (EXECUTE_KNIFE_ROW, EXECUTE_KNIFE_FRAMES, 10.0),
                    Weapon::Fists => (EXECUTE_FISTS_ROW, EXECUTE_FISTS_FRAMES, 12.0),
                    _ => (PUNCH_ROW, 1, 1.0),
                };

                self.char
                    .torso_anim
                    .set_state(exec_row, exec_frames, exec_fps);
                return;
            }
        }
    }

    fn handle_ability(&mut self, input: &GameInput, real_dt: f32) {
        if (input.ability_pressed && self.ability_charge > ABILITY_MIN_ACTIVATION)
            || (self.ability_active && self.ability_charge > 0.0 && input.ability_pressed)
        {
            self.char.speed = PLAYER_SPEED * TIME_SLOW_SPEED_MULT;
            self.ability_charge -= ABILITY_DRAIN_PER_SEC * real_dt;
            self.ability_active = true;
        } else {
            self.char.speed = PLAYER_SPEED;
            self.ability_charge =
                (self.ability_charge + ABILITY_RECHARGE_PER_SEC * real_dt).clamp(0.0, ABILITY_MAX);
            self.ability_active = false;
        }
    }

    fn handle_pickup(&mut self, input: &GameInput, dropped_weapons: &mut Vec<DroppedWeapon>) {
        if input.action_pick_drop {
            if let Some(idx) = dropped_weapons.iter().position(|dropped| {
                dropped
                    .collider()
                    .overlaps(&self.char.get_damage_collider())
            }) {
                let picked = dropped_weapons.remove(idx);

                self.char.pickup_weapon(dropped_weapons, picked);
            } else if self.char.weapon != Weapon::Fists {
                self.char.drop_weapon(dropped_weapons);
            }
        }
    }

    fn handle_move(&mut self, input: &GameInput, game_dt: f32, world_manager: &WorldManager) {
        self.char.is_moving = input.move_dir != Vec2::ZERO;

        if self.char.is_moving {
            let move_vec = input.move_dir.normalize();
            let delta = move_vec * self.char.speed * game_dt;
            self.char.move_char(delta, world_manager.get_active());

            self.char.legs_rotation = move_vec.y.atan2(move_vec.x);
            self.char.legs_anim.update(game_dt);
        } else {
            self.char.legs_anim.reset();
        }
    }

    fn handle_attack(
        &mut self,
        input: &GameInput,
        game_dt: f32,
        audio_manager: &mut AudioManager,
        bullets: &mut Vec<Bullet>,
        last_shot_pos: &mut Option<Vec2>,
    ) {
        if self.char.shoot_cooldown > 0.0 {
            self.char.shoot_cooldown -= game_dt;
        }
        if self.char.attack_timer > 0.0 {
            self.char.attack_timer -= game_dt;
        }

        let is_firearm = self.char.weapon.is_firearm();
        let can_shoot = !is_firearm || self.char.ammo > 0;
        let cooldown_ready = self.char.shoot_cooldown <= 0.0 && self.char.attack_timer <= 0.0;

        let attack_triggered = match self.char.weapon {
            Weapon::Rifle => input.attack_held,
            _ => input.attack_pressed,
        };

        if attack_triggered && !self.char.is_attacking && can_shoot && cooldown_ready {
            if is_firearm {
                let dir = input.aim_world_pos - self.char.pos;

                if self
                    .char
                    .shoot(dir, BulletOwner::Player, audio_manager, bullets, true)
                {
                    *last_shot_pos = Some(self.char.pos);
                }
            } else {
                self.char.start_melee_attack(0.0, audio_manager);
            }

            let (row, frames, fps) = self.char.weapon.anim_info();
            self.char.torso_anim.set_state(row, frames, fps);
        }

        if self.char.is_attacking {
            let animation_finished = self.char.torso_anim.update(game_dt);

            if animation_finished {
                self.char.is_attacking = false;
                let row = self.char.weapon.anim_info().0;
                self.char.torso_anim.set_state(row, 1, 1.0);
            }
        }
    }

    fn update_rotation(&mut self, aim_world_pos: Vec2) {
        if self.char.is_dead {
            return;
        }

        let direction = aim_world_pos - self.char.pos;
        if direction != Vec2::ZERO {
            self.char.rotation = direction.y.atan2(direction.x);
        }
    }

    pub fn restart(&mut self, pos: Vec2) {
        self.char.restart(pos, PLAYER_SPEED);
        self.is_executing = false;
        self.execution_orig_pos = pos;
        self.executing_enemy_idx = None;
        self.ability_active = false;
        self.ability_charge = ABILITY_MAX;
    }

    pub fn stun(&mut self, duration: f32, dropped_weapons: &mut Vec<DroppedWeapon>) {
        if self.char.is_dead {
            return;
        }

        self.ability_active = false;
        self.char.speed = PLAYER_SPEED;

        // Казнь прерывается, игрок возвращается на исходную позицию.
        if self.is_executing {
            self.char.pos = self.execution_orig_pos;
            self.is_executing = false;
            self.executing_enemy_idx = None;
        }

        // При оглушении игрок роняет текущее оружие.
        self.char.knock_char(dropped_weapons, duration);
    }

    pub fn die(&mut self, dropped_weapons: &mut Vec<DroppedWeapon>, cause: DeathCause) {
        self.ability_active = false;
        self.char.speed = PLAYER_SPEED;

        self.char.char_die(dropped_weapons, cause);
    }

    // Отрисовка игрока
    pub fn draw(&self, assets: &Assets) {
        self.char.draw_char_tinted(&assets.player, WHITE);
    }
}
