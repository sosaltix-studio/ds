use crate::SCALE;
use crate::audio::{AudioManager, GameSound};
use crate::bullets::{Bullet, BulletOwner};
use crate::tilemap::TilemapManager;
use crate::weapons::{DroppedWeapon, Weapon};
use macroquad::prelude::*;

pub const PLAYER_SPEED: f32 = 400.0;
pub const ENEMY_SPEED: f32 = 300.0;

pub const MOVE_WIDTH: f32 = 24.0;
pub const MOVE_HEIGHT: f32 = 24.0;

pub const DAMAGE_WIDTH: f32 = 32.0;
pub const DAMAGE_HEIGHT: f32 = 32.0;

// Настройка спрайтов и смещения центра
pub const SPRITE_SIZE: f32 = 48.0;
pub const SCALED_SIZE: f32 = SPRITE_SIZE * SCALE;

// Сдвиг текстур (тайлсет кривой что пиздец)
pub const SPRITE_OFFSET_X: f32 = 4.0;
pub const SPRITE_OFFSET_Y: f32 = 0.0;

// Константы строк и кадров для тайлсета
// Кулаки
pub const PUNCH_ROW: usize = 0;
pub const PUNCH_FRAMES: usize = 7;

// Труба
pub const PIPE_ROW: usize = 1;
pub const PIPE_FRAMES: usize = 7;

// Нож
pub const KNIFE_ROW: usize = 2;
pub const KNIFE_FRAMES: usize = 5;

// Пистолет
pub const PISTOL_ROW: usize = 3;
pub const PISTOL_FRAMES: usize = 2;

// Автомат
pub const RIFLE_ROW: usize = 4;
pub const RIFLE_FRAMES: usize = 2;

pub const SHOTGUN_ROW: usize = 5;
pub const SHOTGUN_FRAMES: usize = 2;

// Ноги
pub const LEGS_ROW: usize = 6;
pub const LEGS_FRAMES: usize = 14;

pub const DEAD_ROW: usize = 7;

// Причина смерти выбирает пару кадров трупа в DEAD_ROW
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeathCause {
    Knife,
    Firearm,
    Blunt,
}

// По два кадра на каждую причину: нож, огнестрел, кулаки/труба
const DEAD_KNIFE_START: usize = 0;
const DEAD_FIREARM_START: usize = 2;
const DEAD_BLUNT_START: usize = 4;

impl DeathCause {
    // Случайный кадр из пары; вызывается один раз в момент смерти
    pub fn dead_frame(self) -> usize {
        let start = match self {
            DeathCause::Knife => DEAD_KNIFE_START,
            DeathCause::Firearm => DEAD_FIREARM_START,
            DeathCause::Blunt => DEAD_BLUNT_START,
        };
        start + rand::gen_range(0usize, 2)
    }
}

pub const KNOCK_ROW: usize = 11;

pub const EXECUTE_PIPE_ROW: usize = 8;
pub const EXECUTE_PIPE_FRAMES: usize = 6;

pub const EXECUTE_FISTS_ROW: usize = 9;
pub const EXECUTE_FISTS_FRAMES: usize = 7;

pub const EXECUTE_KNIFE_ROW: usize = 10;
pub const EXECUTE_KNIFE_FRAMES: usize = 5;

pub const ATTACK_RADIUS: f32 = 100.0;
pub const RIFLE_CD: f32 = 0.1;
pub const PISTOL_CD: f32 = 0.3;
pub const SHOTGUN_CD: f32 = 0.6;
pub const MELEE_ATTACK_TIME: f32 = 0.2;
pub const MELEE_CLOSE_ATTACK_RADIUS: f32 = 20.0;
pub const PLAYER_STUN_TIME: f32 = 0.6;

// Структура анимаций
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimationState {
    pub current_frame: usize,
    frame_timer: f32,
    frame_delay: f32,
    pub num_frames: usize,
    pub row_index: f32,
}

impl AnimationState {
    pub fn new(num_frames: usize, fps: f32, row_index: usize) -> Self {
        Self {
            current_frame: 0,
            frame_timer: 0.0,
            frame_delay: 1.0 / fps,
            num_frames,
            row_index: row_index as f32,
        }
    }

    pub fn update(&mut self, game_dt: f32) -> bool {
        if self.num_frames <= 1 {
            return false;
        }

        self.frame_timer += game_dt;
        if self.frame_timer >= self.frame_delay {
            self.frame_timer -= self.frame_delay;
            let next_frame = self.current_frame + 1;

            if next_frame >= self.num_frames {
                self.current_frame = 0;
                return true;
            } else {
                self.current_frame = next_frame;
            }
        }
        false
    }

    pub fn set_state(&mut self, row: usize, num_frames: usize, fps: f32) {
        self.row_index = row as f32;
        self.num_frames = num_frames;
        self.frame_delay = 1.0 / fps;
        self.current_frame = 0;
        self.frame_timer = 0.0;
    }

    pub fn reset(&mut self) {
        self.current_frame = 0;
        self.frame_timer = 0.0;
    }
}

// Общее состояние нока/оглушения для игрока и врагов.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct KnockState {
    timer: f32,
}

impl KnockState {
    pub const fn new() -> Self {
        Self { timer: 0.0 }
    }

    pub fn is_active(&self) -> bool {
        self.timer > 0.0
    }

    pub fn apply(&mut self, duration: f32) {
        self.timer = self.timer.max(duration);
    }

    pub fn reset(&mut self) {
        self.timer = 0.0;
    }

    // Возвращает true, если нок закончился на этом кадре.
    fn tick(&mut self, game_dt: f32) -> bool {
        if self.timer <= 0.0 {
            return false;
        }

        self.timer = (self.timer - game_dt).max(0.0);
        self.timer <= 0.0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Char {
    pub speed: f32,
    pub rotation: f32,
    pub legs_rotation: f32,
    pub shoot_cooldown: f32,
    pub attack_timer: f32,
    pub torso_anim: AnimationState,
    pub legs_anim: AnimationState,
    pub ammo: u32,
    pub is_moving: bool,
    pub is_attacking: bool,
    pub is_dead: bool,
    pub pos: Vec2,
    pub weapon: Weapon,
    pub knock: KnockState,
}

impl Char {
    pub fn new(speed: f32, init_rot: f32, weapon: Weapon, pos: Vec2) -> Self {
        Self {
            speed,
            rotation: init_rot,
            legs_rotation: init_rot,
            shoot_cooldown: 0.0,
            attack_timer: 0.0,
            torso_anim: AnimationState::new(1, 1.0, PUNCH_ROW),
            legs_anim: AnimationState::new(LEGS_FRAMES, 14.0, LEGS_ROW),
            ammo: weapon.set_default_ammo(),
            weapon,
            is_moving: false,
            is_attacking: false,
            is_dead: false,
            pos,
            knock: KnockState::new(),
        }
    }

    pub fn get_move_collider(&self) -> Rect {
        Rect::new(
            self.pos.x - MOVE_WIDTH / 2.0,
            self.pos.y - MOVE_HEIGHT / 2.0,
            MOVE_WIDTH,
            MOVE_HEIGHT,
        )
    }

    pub fn get_damage_collider(&self) -> Rect {
        Rect::new(
            self.pos.x - DAMAGE_WIDTH / 2.0,
            self.pos.y - DAMAGE_HEIGHT / 2.0,
            DAMAGE_WIDTH,
            DAMAGE_HEIGHT,
        )
    }

    pub fn move_char(&mut self, move_vec: Vec2, active_map: &TilemapManager) {
        if move_vec == Vec2::ZERO {
            return;
        }
        let old_x = self.pos.x;
        self.pos.x += move_vec.x;
        if active_map.check_collision(self.get_move_collider()) {
            self.pos.x = old_x;
        }

        let old_y = self.pos.y;
        self.pos.y += move_vec.y;
        if active_map.check_collision(self.get_move_collider()) {
            self.pos.y = old_y;
        }
    }

    pub fn char_die(&mut self, dropped_weapons: &mut Vec<DroppedWeapon>, cause: DeathCause) {
        if self.is_dead {
            return;
        }
        self.is_attacking = false;
        self.is_dead = true;

        self.drop_weapon(dropped_weapons);

        self.torso_anim.set_state(DEAD_ROW, 1, 1.0);
        self.torso_anim.current_frame = cause.dead_frame();
        self.knock.reset();
    }

    pub fn knock_char(&mut self, dropped_weapons: &mut Vec<DroppedWeapon>, duration: f32) {
        self.knock.apply(duration);

        self.is_moving = false;
        self.is_attacking = false;
        self.attack_timer = 0.0;
        self.legs_anim.reset();

        self.drop_weapon(dropped_weapons);

        self.torso_anim.set_state(KNOCK_ROW, 1, 1.0);
    }

    pub fn update_knock(&mut self, game_dt: f32, advance_timer: bool) -> bool {
        if !self.knock.is_active() {
            return false;
        }

        self.is_moving = false;
        self.is_attacking = false;
        self.legs_anim.reset();

        if advance_timer && self.knock.tick(game_dt) {
            let (row, frames, fps) = self.weapon.anim_info();
            self.torso_anim.set_state(row, frames, fps);
        }

        true
    }

    // Отрисовка персонажа с произвольным цветом/прозрачностью (послеобразы и т.п.)
    pub fn draw_char_tinted(&self, texture: &Texture2D, color: Color) {
        let half_scaled_size = SCALED_SIZE / 2.0;
        let visual_offset = vec2(SPRITE_OFFSET_X * SCALE, SPRITE_OFFSET_Y * SCALE);

        // Ноги
        if !self.is_dead && !self.knock.is_active() {
            let legs_src_x = self.legs_anim.current_frame as f32 * SPRITE_SIZE;
            let legs_src_y = self.legs_anim.row_index * SPRITE_SIZE;

            draw_texture_ex(
                texture,
                self.pos.x - half_scaled_size,
                self.pos.y - half_scaled_size,
                color,
                DrawTextureParams {
                    dest_size: Some(vec2(SCALED_SIZE, SCALED_SIZE)),
                    source: Some(Rect::new(legs_src_x, legs_src_y, SPRITE_SIZE, SPRITE_SIZE)),
                    rotation: self.legs_rotation,
                    pivot: Some(self.pos),
                    ..Default::default()
                },
            );
        }

        // Торс
        let torso_src_x = self.torso_anim.current_frame as f32 * SPRITE_SIZE;
        let torso_src_y = self.torso_anim.row_index * SPRITE_SIZE;

        draw_texture_ex(
            texture,
            self.pos.x - half_scaled_size + visual_offset.x,
            self.pos.y - half_scaled_size + visual_offset.y,
            color,
            DrawTextureParams {
                dest_size: Some(vec2(SCALED_SIZE, SCALED_SIZE)),
                source: Some(Rect::new(
                    torso_src_x,
                    torso_src_y,
                    SPRITE_SIZE,
                    SPRITE_SIZE,
                )),
                rotation: self.rotation,
                pivot: Some(self.pos),
                ..Default::default()
            },
        );
    }

    pub fn restart(&mut self, pos: Vec2, speed: f32) {
        self.pos = pos;
        self.rotation = 0.0;
        self.legs_rotation = 0.0;
        self.legs_anim.reset();
        self.is_moving = false;
        self.weapon = Weapon::Fists;
        self.torso_anim.set_state(PUNCH_ROW, PUNCH_FRAMES, 1.0);
        self.ammo = 0;
        self.is_attacking = false;
        self.is_dead = false;
        self.shoot_cooldown = 0.0;
        self.attack_timer = 0.0;
        self.knock.reset();
        self.speed = speed;
    }

    pub fn set_weapon(&mut self, weapon: Weapon, ammo: Option<u32>) {
        self.weapon = weapon;
        match ammo {
            Some(a) => self.ammo = a,
            _ => self.ammo = weapon.set_default_ammo(),
        };
        self.is_attacking = false;
        let row = self.weapon.anim_info().0;
        self.torso_anim.set_state(row, 1, 1.0);
    }

    pub fn shoot(
        &mut self,
        dir: Vec2,
        owner: BulletOwner,
        audio_manager: &mut AudioManager,
        bullets: &mut Vec<Bullet>,
        play_reload: bool,
    ) -> bool {
        if !self.weapon.is_firearm() || self.ammo == 0 {
            return false;
        }

        self.is_attacking = true;
        self.ammo = self.ammo.saturating_sub(1);

        match self.weapon {
            Weapon::Shotgun => {
                let pellets = 6;
                let spread_angle = 0.15;
                let base_angle = dir.y.atan2(dir.x);

                for i in 0..pellets {
                    let offset = (i as f32 / (pellets - 1) as f32 - 0.5) * spread_angle;
                    let angle = base_angle + offset;
                    let pellet_dir = vec2(angle.cos(), angle.sin());
                    bullets.push(Bullet::new(self.pos, pellet_dir, owner));
                }

                audio_manager.play(GameSound::Shotgun);
                if play_reload {
                    audio_manager.play(GameSound::ShotgunReload);
                }
                self.shoot_cooldown = SHOTGUN_CD;
            }
            Weapon::Rifle => {
                bullets.push(Bullet::new(self.pos, dir, owner));
                audio_manager.play(GameSound::Ak47);
                self.shoot_cooldown = RIFLE_CD;
            }
            Weapon::Pistol => {
                bullets.push(Bullet::new(self.pos, dir, owner));
                audio_manager.play(GameSound::Pistol);
                self.shoot_cooldown = PISTOL_CD;
            }
            _ => return false,
        }

        true
    }

    pub fn start_melee_attack(&mut self, cooldown: f32, audio_manager: &mut AudioManager) {
        if self.is_attacking {
            return;
        }

        self.is_attacking = true;
        self.attack_timer = MELEE_ATTACK_TIME;
        self.shoot_cooldown = cooldown;
        audio_manager.play(GameSound::Swosh);
    }

    pub fn drop_weapon(&mut self, dropped_weapons: &mut Vec<DroppedWeapon>) {
        if self.weapon != Weapon::Fists {
            dropped_weapons.push(DroppedWeapon::new(
                self.pos,
                self.weapon,
                self.ammo,
                self.rotation,
            ));
            self.set_weapon(Weapon::Fists, None);
        }
    }

    pub fn pickup_weapon(
        &mut self,
        dropped_weapons: &mut Vec<DroppedWeapon>,
        picked: DroppedWeapon,
    ) {
        self.drop_weapon(dropped_weapons);
        self.is_attacking = false;
        self.weapon = picked.weapon;
        self.ammo = picked.ammo;

        let row = self.weapon.anim_info().0;

        self.torso_anim.set_state(row, 1, 1.0);
    }

    pub fn clamp_to_bounds(&mut self, active_map: &TilemapManager) {
        let bounds = active_map.bounds();
        self.pos.x = self.pos.x.clamp(0.0, bounds.w);
        self.pos.y = self.pos.y.clamp(0.0, bounds.h);
    }
}

pub fn is_in_attack_sector(
    attacker_pos: Vec2,
    attacker_rot: f32,
    target_pos: Vec2,
    max_dist: f32,
) -> bool {
    let to_target = target_pos - attacker_pos;
    let dist = to_target.length();
    if dist > max_dist || dist < 0.001 {
        return false;
    }
    let forward = vec2(attacker_rot.cos(), attacker_rot.sin());
    let dir = to_target / dist;
    forward.dot(dir) >= 0.0
}
