use crate::assets::Assets;
use crate::audio::{AudioManager, GameSound};
use crate::bullets::{Bullet, BulletOwner};
use crate::entity::*;
use crate::player::Player;
use crate::tilemap::{TilemapManager, WorldManager};
use crate::weapons::*;
use macroquad::prelude::*;

const BACK_VISION_RADIUS: f32 = 300.0;
const RANGED_RETREAT_DISTANCE: f32 = 180.0;
const RETREAT_HYSTERESIS: f32 = 60.0;
const REACTION_TIME: f32 = 0.2;
const ROTATION_SPEED: f32 = 30.0;
const MELEE_ATTACK_CD: f32 = 0.5;
const FISTS_ATTACK_CD: f32 = 1.0;
const WEAPON_PICKUP_RADIUS: f32 = 32.0;

fn rotate_towards(current: f32, target: f32, max_delta: f32) -> f32 {
    let diff = (target - current + std::f32::consts::PI).rem_euclid(2.0 * std::f32::consts::PI)
        - std::f32::consts::PI;
    if diff.abs() <= max_delta {
        target
    } else {
        current + diff.signum() * max_delta
    }
}

// Состояния
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EnemyState {
    Waiting,
    Patrol,
    MeleeChase,
    RangedChase,
    SeekWeapon,
}

// Структура врага
#[derive(Debug, Clone, PartialEq)]
pub struct Enemy {
    pub char: Char,
    pub blood_spawned: bool,
    pub state: EnemyState,
    pub patrol_dir: Vec2,
    pub reaction_timer: f32,
    pub last_known_pos: Option<Vec2>,
    path: Vec<Vec2>,
    path_index: usize,
    path_target: Option<Vec2>,
    repath_timer: f32,
}

impl Enemy {
    pub fn new(pos: Vec2, weapon: Weapon, patrol_dir: Vec2) -> Self {
        let dir = patrol_dir.normalize_or_zero();
        let initial_rot = if dir != Vec2::ZERO {
            dir.y.atan2(dir.x)
        } else {
            0.0
        };

        Self {
            char: Char::new(ENEMY_SPEED, initial_rot, weapon, pos),
            blood_spawned: false,
            state: EnemyState::Patrol,
            patrol_dir: dir,
            reaction_timer: REACTION_TIME,
            last_known_pos: None,
            path: Vec::new(),
            path_index: 0,
            path_target: None,
            repath_timer: 0.0,
        }
    }

    // Враг для сценарной сцены: стоит, смотрит на игрока и не агрится,
    // пока его не отпустят через release().
    pub fn waiting(pos: Vec2, weapon: Weapon, facing: Vec2) -> Self {
        let mut enemy = Self::new(pos, weapon, facing);
        enemy.state = EnemyState::Waiting;
        enemy
    }

    pub fn update(
        &mut self,
        game_dt: f32,
        audio_manager: &mut AudioManager,
        player: &mut Player,
        world_manager: &WorldManager,
        dropped_weapons: &mut Vec<DroppedWeapon>,
        bullets: &mut Vec<Bullet>,
    ) {
        if self.char.is_dead {
            return;
        }

        self.repath_timer = (self.repath_timer - game_dt).max(0.0);

        let dist_to_player = self.char.pos.distance(player.char.pos);

        let sees_player = {
            let active_map = world_manager.get_active();

            if self.handle_knock(game_dt, player) {
                return;
            }

            if self.handle_dead(player, dropped_weapons, audio_manager, active_map) {
                return;
            }

            if self.state == EnemyState::Waiting {
                self.face_towards(player.char.pos);
                self.char.is_moving = false;
                self.char.is_attacking = false;
                self.char.legs_anim.reset();
                return;
            }

            self.handle_see(game_dt, player, dist_to_player, active_map)
        };

        self.drop_empty_weapon(dropped_weapons);
        self.update_weapon_state(sees_player, dropped_weapons.as_slice());

        self.handle_state(
            game_dt,
            sees_player,
            dist_to_player,
            audio_manager,
            world_manager,
            dropped_weapons,
            player,
            bullets,
        );

        if self.char.shoot_cooldown > 0.0 {
            self.char.shoot_cooldown -= game_dt;
        }

        self.handle_anim(game_dt);

        self.char.clamp_to_bounds(world_manager.get_active());
    }

    fn handle_knock(&mut self, game_dt: f32, player: &Player) -> bool {
        if !self.char.knock.is_active() {
            return false;
        }

        self.clear_path();
        self.char.update_knock(game_dt, !player.is_executing);
        true
    }

    fn handle_dead(
        &mut self,
        player: &Player,
        dropped_weapons: &mut Vec<DroppedWeapon>,
        audio_manager: &mut AudioManager,
        active_map: &TilemapManager,
    ) -> bool {
        let player_can_hit = (player.char.is_attacking
            && is_in_attack_sector(
                player.char.pos,
                player.char.rotation,
                self.char.pos,
                ATTACK_RADIUS,
            ))
            && active_map.has_line_of_sight(player.char.pos, self.char.pos);

        if player_can_hit {
            match player.char.weapon {
                Weapon::Fists => {
                    if !self.char.knock.is_active() {
                        self.char.knock_char(dropped_weapons, 4.0);
                        return true;
                    }
                }
                Weapon::Knife => {
                    audio_manager.play(GameSound::Knife);
                    self.die(dropped_weapons, DeathCause::Knife);
                    return true;
                }
                Weapon::Pipe => {
                    audio_manager.play(GameSound::Pipe);
                    self.die(dropped_weapons, DeathCause::Blunt);
                    return true;
                }
                _ => {}
            }
        }
        false
    }

    fn handle_see(
        &mut self,
        game_dt: f32,
        player: &Player,
        dist_to_player: f32,
        active_map: &TilemapManager,
    ) -> bool {
        let forward = vec2(self.char.rotation.cos(), self.char.rotation.sin());
        let to_player = player.char.pos - self.char.pos;

        let is_in_vision_sector = if dist_to_player > 0.001 {
            let dot = forward.dot(to_player / dist_to_player);
            if dot >= 0.0 {
                true
            } else {
                dist_to_player <= BACK_VISION_RADIUS
            }
        } else {
            true
        };

        let sees_player = !player.char.is_dead
            && is_in_vision_sector
            && active_map.has_line_of_sight(self.char.pos, player.char.pos);

        if sees_player {
            self.reaction_timer = (self.reaction_timer - game_dt).max(0.0);
            self.last_known_pos = Some(player.char.pos);
            self.chase_state();
        } else {
            self.reaction_timer = REACTION_TIME;
            if let Some(target) = self.last_known_pos {
                if self.char.pos.distance(target) < 20.0 {
                    self.last_known_pos = None;
                    self.state = EnemyState::Patrol;
                } else {
                    self.chase_state();
                }
            } else {
                self.state = EnemyState::Patrol;
            }
        }

        sees_player
    }

    fn needs_weapon(&self) -> bool {
        match self.char.weapon {
            Weapon::Fists => true,
            Weapon::Pistol | Weapon::Rifle | Weapon::Shotgun => self.char.ammo == 0,
            _ => false,
        }
    }

    fn drop_empty_weapon(&mut self, dropped_weapons: &mut Vec<DroppedWeapon>) {
        if self.char.weapon.is_firearm() && self.char.ammo == 0 {
            self.char.drop_weapon(dropped_weapons);
            self.clear_path();
        }
    }

    fn usable_weapon(dropped: &DroppedWeapon) -> bool {
        dropped.weapon.is_melee() || dropped.ammo > 0
    }

    fn nearest_usable_weapon(&self, dropped_weapons: &[DroppedWeapon]) -> Option<(usize, Vec2)> {
        dropped_weapons
            .iter()
            .enumerate()
            .filter(|(_, dropped)| Self::usable_weapon(dropped))
            .min_by(|(_, a), (_, b)| {
                self.char
                    .pos
                    .distance_squared(a.pos)
                    .total_cmp(&self.char.pos.distance_squared(b.pos))
            })
            .map(|(idx, dropped)| (idx, dropped.pos))
    }

    fn update_weapon_state(&mut self, sees_player: bool, dropped_weapons: &[DroppedWeapon]) {
        if !self.needs_weapon() {
            return;
        }

        if self.nearest_usable_weapon(dropped_weapons).is_some() {
            self.state = EnemyState::SeekWeapon;
        } else if self.state == EnemyState::SeekWeapon {
            // Оружие забрал кто-то другой — возвращаемся к обычному поведению.
            if sees_player || self.last_known_pos.is_some() {
                self.chase_state();
            } else {
                self.state = EnemyState::Patrol;
            }
        }
    }

    fn clear_path(&mut self) {
        self.path.clear();
        self.path_index = 0;
        self.path_target = None;
        self.repath_timer = 0.0;
    }

    fn update_path(&mut self, target: Vec2, active_map: &TilemapManager, direct_clear: bool) {
        // Прямой путь с учётом габаритов свободен — маршрут не нужен.
        if direct_clear {
            self.path.clear();
            self.path_index = 0;
            self.path_target = Some(target);
            self.repath_timer = 0.0;
            return;
        }

        let target_cell = active_map.tile_of(target);
        let target_changed = match self.path_target {
            Some(prev_target) => active_map.tile_of(prev_target) != target_cell,
            None => true,
        };

        if target_changed || self.repath_timer <= 0.0 {
            self.path = active_map.find_path(self.char.pos, target);
            self.path_index = 0;
            self.path_target = Some(target);
            self.repath_timer = 0.25;
        } else {
            // Храним точную цель, к которой построен маршрут.
            self.path_target = Some(target);
        }
    }

    fn chase_move(
        &mut self,
        target: Vec2,
        active_map: &TilemapManager,
        game_dt: f32,
        face_movement: bool,
    ) {
        let half_extents = vec2(MOVE_WIDTH * 0.5, MOVE_HEIGHT * 0.5);
        let direct_clear = active_map.has_clear_path(self.char.pos, target, half_extents);
        self.update_path(target, active_map, direct_clear);

        // Пропускаем уже достигнутые точки маршрута.
        while self.path_index < self.path.len()
            && self.char.pos.distance_squared(self.path[self.path_index]) <= 4.0
        {
            self.path_index += 1;
        }

        let (dir, step, waypoint) = if direct_clear {
            let to_target = target - self.char.pos;
            let dist = to_target.length();
            if dist <= 0.001 {
                self.char.is_moving = false;
                return;
            }
            (to_target / dist, self.char.speed * game_dt, target)
        } else if self.path_index < self.path.len() {
            let waypoint = self.path[self.path_index];
            let to_waypoint = waypoint - self.char.pos;
            let dist = to_waypoint.length();
            if dist <= 0.001 {
                self.char.is_moving = false;
                return;
            }
            // Не проскакиваем точку: иначе враг срезает угол корпусом.
            (
                to_waypoint / dist,
                (self.char.speed * game_dt).min(dist),
                waypoint,
            )
        } else {
            let to_target = target - self.char.pos;
            let dist = to_target.length();
            if dist <= 0.001 {
                self.char.is_moving = false;
                return;
            }
            (to_target / dist, self.char.speed * game_dt, target)
        };

        self.char.is_moving = self.move_with_avoidance(dir, step, waypoint, active_map);

        if face_movement {
            let target_rot = dir.y.atan2(dir.x);
            self.char.rotation =
                rotate_towards(self.char.rotation, target_rot, ROTATION_SPEED * game_dt);
            self.char.legs_rotation = self.char.rotation;
        }

        // Если даже обход не помог — на следующем кадре перестроим маршрут.
        if !self.char.is_moving {
            self.path_target = None;
            self.repath_timer = 0.0;
        }
    }

    // Движение с объездом углов: если желаемое направление упёрлось в стену,
    // пробуем соседние углы и выбираем тот, что приближает к цели.
    fn move_with_avoidance(
        &mut self,
        dir: Vec2,
        step: f32,
        goal: Vec2,
        active_map: &TilemapManager,
    ) -> bool {
        let start = self.char.pos;
        self.char.move_char(dir * step, active_map);
        if self.char.pos.distance_squared(start) > 0.01 {
            return true;
        }

        let base_angle = dir.y.atan2(dir.x);
        let mut best: Option<(Vec2, f32)> = None;

        for offset in [0.6f32, -0.6, 1.2, -1.2, 1.8, -1.8] {
            let angle = base_angle + offset;
            let step_vec = vec2(angle.cos(), angle.sin()) * step;
            let candidate = start;
            self.char.move_char(step_vec, active_map);

            if candidate.distance_squared(start) <= 0.01 {
                continue;
            }

            let dist_to_goal = candidate.distance_squared(goal);
            if best.map_or(true, |(_, best_dist)| dist_to_goal < best_dist) {
                best = Some((candidate, dist_to_goal));
            }
        }

        if let Some((candidate, _)) = best {
            self.char.pos = candidate;
            true
        } else {
            false
        }
    }

    fn handle_state(
        &mut self,
        game_dt: f32,
        sees_player: bool,
        dist_to_player: f32,
        audio_manager: &mut AudioManager,
        world_manager: &WorldManager,
        dropped_weapons: &mut Vec<DroppedWeapon>,
        player: &mut Player,
        bullets: &mut Vec<Bullet>,
    ) {
        let active_map = world_manager.get_active();

        match self.state {
            EnemyState::Waiting => {}

            EnemyState::SeekWeapon => {
                self.char.is_attacking = false;

                if let Some((idx, weapon_pos)) = self.nearest_usable_weapon(dropped_weapons) {
                    if self.char.pos.distance_squared(weapon_pos) <= WEAPON_PICKUP_RADIUS {
                        let picked = dropped_weapons.remove(idx);
                        self.char.pickup_weapon(dropped_weapons, picked);
                        self.clear_path();

                        if sees_player || self.last_known_pos.is_some() {
                            self.chase_state();
                        } else {
                            self.state = EnemyState::Patrol;
                        }
                    } else {
                        self.chase_move(weapon_pos, active_map, game_dt, true);
                    }
                } else {
                    self.char.is_moving = false;
                    self.clear_path();

                    if sees_player || self.last_known_pos.is_some() {
                        self.chase_state();
                    } else {
                        self.state = EnemyState::Patrol;
                    }
                }
            }

            EnemyState::Patrol => {
                self.clear_path();

                if self.patrol_dir != Vec2::ZERO {
                    let move_vec = self.patrol_dir * self.char.speed * game_dt;
                    let old_pos = self.char.pos;

                    self.char.pos += move_vec;
                    self.char.is_moving = true;

                    let bounds = active_map.bounds();
                    let hit_obstacle = active_map.check_collision(self.char.get_move_collider())
                        || self.char.get_move_collider().x < 0.0
                        || self.char.get_move_collider().x + self.char.get_move_collider().w
                            > bounds.w
                        || self.char.get_move_collider().y < 0.0
                        || self.char.get_move_collider().y + self.char.get_move_collider().h
                            > bounds.h;

                    if hit_obstacle {
                        self.char.pos = old_pos;
                        self.patrol_dir = -self.patrol_dir;
                    }

                    let target_rot = self.patrol_dir.y.atan2(self.patrol_dir.x);
                    self.char.rotation =
                        rotate_towards(self.char.rotation, target_rot, ROTATION_SPEED * game_dt);
                    self.char.legs_rotation = self.char.rotation;
                } else {
                    self.char.is_moving = false;
                }
            }

            EnemyState::MeleeChase => {
                let target = if sees_player {
                    player.char.pos
                } else {
                    self.last_known_pos.unwrap_or(player.char.pos)
                };

                if sees_player && dist_to_player < MELEE_CLOSE_ATTACK_RADIUS {
                    self.char.is_moving = false;
                    self.clear_path();
                } else {
                    self.chase_move(target, active_map, game_dt, true);
                }

                let fists_ready =
                    self.char.weapon != Weapon::Fists || !player.char.knock.is_active();

                if sees_player
                    && dist_to_player < ATTACK_RADIUS
                    && self.char.shoot_cooldown <= 0.0
                    && fists_ready
                {
                    let cooldown = if self.char.weapon == Weapon::Fists {
                        FISTS_ATTACK_CD
                    } else {
                        MELEE_ATTACK_CD
                    };
                    self.char.start_melee_attack(cooldown, audio_manager);
                }

                if self.char.is_attacking && self.char.attack_timer > 0.0 {
                    self.char.attack_timer -= game_dt;
                    if self.char.attack_timer <= 0.0 {
                        let enemy_can_hit = (is_in_attack_sector(
                            self.char.pos,
                            self.char.rotation,
                            player.char.pos,
                            ATTACK_RADIUS,
                        ) || self.char.pos.distance(player.char.pos)
                            <= MELEE_CLOSE_ATTACK_RADIUS)
                            && active_map.has_line_of_sight(self.char.pos, player.char.pos);
                        if enemy_can_hit && !player.char.is_dead {
                            match self.char.weapon {
                                Weapon::Knife => {
                                    audio_manager.play(GameSound::Knife);
                                    player.die(dropped_weapons, DeathCause::Knife);
                                }
                                Weapon::Pipe => {
                                    audio_manager.play(GameSound::Pipe);
                                    player.die(dropped_weapons, DeathCause::Blunt);
                                }
                                Weapon::Fists => {
                                    player.stun(PLAYER_STUN_TIME, dropped_weapons);
                                }
                                _ => {
                                    player.stun(PLAYER_STUN_TIME, dropped_weapons);
                                }
                            }
                        }
                    }
                }
            }

            EnemyState::RangedChase => {
                if sees_player {
                    let dir_to_player = (player.char.pos - self.char.pos).normalize_or_zero();
                    let mut is_aimed = false;

                    if dir_to_player != Vec2::ZERO {
                        let target_rot = dir_to_player.y.atan2(dir_to_player.x);
                        self.char.rotation = rotate_towards(
                            self.char.rotation,
                            target_rot,
                            ROTATION_SPEED * game_dt,
                        );
                        self.char.legs_rotation = self.char.rotation;

                        let angle_diff = (target_rot - self.char.rotation + std::f32::consts::PI)
                            .rem_euclid(2.0 * std::f32::consts::PI)
                            - std::f32::consts::PI;
                        if angle_diff.abs() < 0.3 {
                            is_aimed = true;
                        }
                    }

                    if dist_to_player < RANGED_RETREAT_DISTANCE {
                        let away_dir = if dir_to_player == Vec2::ZERO {
                            -vec2(self.char.rotation.cos(), self.char.rotation.sin())
                        } else {
                            -dir_to_player
                        };
                        let retreat_goal = self.char.pos + away_dir * 100.0;
                        self.clear_path();
                        self.char.is_moving = self.move_with_avoidance(
                            away_dir,
                            self.char.speed * game_dt,
                            retreat_goal,
                            active_map,
                        );
                    } else if dist_to_player > RANGED_RETREAT_DISTANCE + RETREAT_HYSTERESIS {
                        self.chase_move(player.char.pos, active_map, game_dt, false);
                    } else {
                        self.char.is_moving = false;
                        self.clear_path();
                    }
                    if self.char.shoot_cooldown <= 0.0
                        && self.reaction_timer <= 0.0
                        && is_aimed
                        && active_map.has_line_of_sight(self.char.pos, player.char.pos)
                        && self.char.ammo > 0
                    {
                        self.char.shoot(
                            dir_to_player,
                            BulletOwner::Enemy,
                            audio_manager,
                            bullets,
                            false,
                        );
                    }
                } else if let Some(target_pos) = self.last_known_pos {
                    self.char.is_attacking = false;
                    self.chase_move(target_pos, active_map, game_dt, true);
                } else {
                    self.char.is_moving = false;
                    self.clear_path();
                }
            }
        }
    }

    fn handle_anim(&mut self, game_dt: f32) {
        if !self.char.is_attacking {
            let (row, frames, fps) = self.char.weapon.anim_info();
            self.char.torso_anim.set_state(row, frames, fps);
        }

        if self.char.is_attacking {
            let animation_finished = self.char.torso_anim.update(game_dt);

            if animation_finished {
                let keep_shooting =
                    self.char.weapon == Weapon::Rifle && self.state == EnemyState::RangedChase;

                if keep_shooting {
                    self.char.torso_anim.reset();
                } else {
                    self.char.is_attacking = false;
                    let row = self.char.weapon.anim_info().0;
                    self.char.torso_anim.set_state(row, 1, 1.0);
                }
            }
        }

        if self.char.is_moving {
            self.char.legs_anim.update(game_dt);
        } else {
            self.char.legs_anim.reset();
        }
    }

    pub fn chase_state(&mut self) {
        self.state = match self.char.weapon {
            Weapon::Rifle | Weapon::Pistol | Weapon::Shotgun => EnemyState::RangedChase,
            _ => EnemyState::MeleeChase,
        }
    }

    fn face_towards(&mut self, target: Vec2) {
        let to_target = target - self.char.pos;
        if to_target.length_squared() <= 1.0 {
            return;
        }

        let rotation = to_target.y.atan2(to_target.x);
        self.char.rotation = rotation;
        self.char.legs_rotation = rotation;
    }

    // Отпускает врага из сценарного ожидания в обычный бой.
    pub fn release(&mut self, player_pos: Vec2) {
        if self.state == EnemyState::Waiting {
            self.last_known_pos = Some(player_pos);
            self.chase_state();
        }
    }

    pub fn die(&mut self, dropped_weapons: &mut Vec<DroppedWeapon>, cause: DeathCause) {
        self.clear_path();
        self.char.char_die(dropped_weapons, cause);
    }

    pub fn draw(&self, assets: &Assets) {
        self.char.draw_char_tinted(&assets.enemy, WHITE);
    }
}

pub fn alert_enemies(enemies: &mut [Enemy], shot_pos: Vec2) {
    const SOUND_RADIUS: f32 = 1000.0;
    for enemy in enemies.iter_mut() {
        if !enemy.char.is_dead && enemy.char.pos.distance(shot_pos) <= SOUND_RADIUS {
            enemy.last_known_pos = Some(shot_pos);
            if enemy.state == EnemyState::Patrol {
                enemy.chase_state();
            }
        }
    }
}
