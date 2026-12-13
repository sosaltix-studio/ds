pub const SCALE: f32 = 2.2;

// Боёвка
pub const ATTACK_RADIUS: f32 = 100.0;
pub const MELEE_ATTACK_TIME: f32 = 0.2;
pub const MELEE_CLOSE_ATTACK_RADIUS: f32 = 20.0;
pub const PLAYER_STUN_TIME: f32 = 0.6;

// Персонажи
pub const PLAYER_SPEED: f32 = 400.0;
pub const ENEMY_SPEED: f32 = 300.0;
pub const MOVE_WIDTH: f32 = 24.0;
pub const MOVE_HEIGHT: f32 = 24.0;
pub const DAMAGE_WIDTH: f32 = 32.0;
pub const DAMAGE_HEIGHT: f32 = 32.0;

// Замедление времени
pub const TIME_SLOW_FACTOR: f32 = 0.3;
pub const TIME_SLOW_SPEED_MULT: f32 = 2.0;
pub const ABILITY_MAX: f32 = 100.0;
pub const ABILITY_MIN_ACTIVATION: f32 = 20.0;
pub const ABILITY_DRAIN_PER_SEC: f32 = 30.0;
pub const ABILITY_RECHARGE_PER_SEC: f32 = 10.0;

// Враги
pub const BACK_VISION_RADIUS: f32 = 300.0;
pub const RANGED_RETREAT_DISTANCE: f32 = 180.0;
pub const RETREAT_HYSTERESIS: f32 = 60.0;
pub const REACTION_TIME: f32 = 0.2;
pub const ROTATION_SPEED: f32 = 30.0;
pub const MELEE_ATTACK_CD: f32 = 0.5;
pub const FISTS_ATTACK_CD: f32 = 1.0;
pub const FISTS_KNOCK_TIME: f32 = 4.0;
pub const WEAPON_PICKUP_RADIUS: f32 = 32.0;
pub const REPATH_INTERVAL: f32 = 0.25;
pub const AIM_TOLERANCE: f32 = 0.3;
pub const RETREAT_GOAL_DISTANCE: f32 = 100.0;
pub const ALERT_RADIUS: f32 = 1000.0;

// Оружие
pub const RIFLE_AMMO: u32 = 30;
pub const PISTOL_AMMO: u32 = 12;
pub const SHOTGUN_AMMO: u32 = 6;
pub const SHOTGUN_PELLETS: usize = 6;
pub const SHOTGUN_SPREAD: f32 = 0.15;
pub const DROPPED_WEAPON_WIDTH: f32 = 90.0;
pub const DROPPED_WEAPON_HEIGHT: f32 = 90.0;
pub const RIFLE_CD: f32 = 0.1;
pub const PISTOL_CD: f32 = 0.3;
pub const SHOTGUN_CD: f32 = 0.6;

// Прицеливание
pub const LOCK_RADIUS: f32 = 100.0;

// Пули
pub const BULLET_SPEED: f32 = 3000.0;
pub const BULLET_LIFETIME: f32 = 2.0;
pub const BULLET_WIDTH: f32 = 3.0;
pub const BULLET_HEIGHT: f32 = 3.0;
pub const BULLET_STEP_SIZE: f32 = 8.0;

// Камера
pub const MAX_LOOK_OFFSET: f32 = 300.0;
pub const CAMERA_SMOOTH_SPEED: f32 = 4.0;
