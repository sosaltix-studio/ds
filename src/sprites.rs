use crate::config::SCALE;

// Настройка спрайтов и смещения центра
pub const SPRITE_SIZE: f32 = 48.0;
pub const SCALED_SIZE: f32 = SPRITE_SIZE * SCALE;
pub const DROPPED_WEAPON_SCALE: f32 = 2.4;

// Сдвиг текстур (тайлсет кривой что пиздец)
pub const SPRITE_OFFSET_X: f32 = 4.0;
pub const SPRITE_OFFSET_Y: f32 = 0.0;

// Индексы выброшенного оружия
pub const PIPE_IDX: f32 = 0.0;
pub const KNIFE_IDX: f32 = 1.0;
pub const PISTOL_IDX: f32 = 2.0;
pub const RIFLE_IDX: f32 = 3.0;
pub const SHOTGUN_IDX: f32 = 4.0;

// Анимации добивания
pub const EXECUTE_PIPE_ROW: usize = 8;
pub const EXECUTE_PIPE_FRAMES: usize = 6;

pub const EXECUTE_FISTS_ROW: usize = 9;
pub const EXECUTE_FISTS_FRAMES: usize = 7;

pub const EXECUTE_KNIFE_ROW: usize = 10;
pub const EXECUTE_KNIFE_FRAMES: usize = 5;

// Анимации с оружием
pub const PUNCH_ROW: usize = 0;
pub const PUNCH_FRAMES: usize = 7;

pub const PIPE_ROW: usize = 1;
pub const PIPE_FRAMES: usize = 7;

pub const KNIFE_ROW: usize = 2;
pub const KNIFE_FRAMES: usize = 5;

pub const PISTOL_ROW: usize = 3;
pub const PISTOL_FRAMES: usize = 2;

pub const RIFLE_ROW: usize = 4;
pub const RIFLE_FRAMES: usize = 2;

pub const SHOTGUN_ROW: usize = 5;
pub const SHOTGUN_FRAMES: usize = 2;

// Анимация ног
pub const LEGS_ROW: usize = 6;
pub const LEGS_FRAMES: usize = 14;

// Спрайт мёртвого персонажа
pub const DEAD_ROW: usize = 7;

// Причины смерти
pub const DEAD_KNIFE_START: usize = 0;
pub const DEAD_FIREARM_START: usize = 2;
pub const DEAD_BLUNT_START: usize = 4;

// Спрайт нокнутого персонажа
pub const KNOCK_ROW: usize = 11;
