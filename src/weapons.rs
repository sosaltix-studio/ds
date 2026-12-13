use crate::assets::Assets;
use crate::config::*;
use crate::sprites::*;
use macroquad::prelude::*;

// Влад иди нахуй
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Weapon {
    Fists,
    Pipe,
    Knife,
    Pistol,
    Rifle,
    Shotgun,
}

impl Weapon {
    pub fn anim_info(&self) -> (usize, usize, f32) {
        match self {
            Weapon::Fists => (PUNCH_ROW, PUNCH_FRAMES, 14.0),
            Weapon::Pipe => (PIPE_ROW, PIPE_FRAMES, 14.0),
            Weapon::Knife => (KNIFE_ROW, KNIFE_FRAMES, 12.0),
            Weapon::Pistol => (PISTOL_ROW, PISTOL_FRAMES, 12.0),
            Weapon::Rifle => (RIFLE_ROW, RIFLE_FRAMES, 14.0),
            Weapon::Shotgun => (SHOTGUN_ROW, SHOTGUN_FRAMES, 12.0),
        }
    }

    pub fn set_default_ammo(&self) -> u32 {
        match self {
            Weapon::Rifle => RIFLE_AMMO,
            Weapon::Pistol => PISTOL_AMMO,
            Weapon::Shotgun => SHOTGUN_AMMO,
            _ => 0,
        }
    }

    pub fn is_firearm(&self) -> bool {
        matches!(self, Weapon::Pistol | Weapon::Rifle | Weapon::Shotgun)
    }

    pub fn is_melee(&self) -> bool {
        matches!(self, Weapon::Pipe | Weapon::Knife)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DroppedWeapon {
    pub pos: Vec2,
    pub weapon: Weapon,
    pub ammo: u32,
    pub rotation: f32,
}

impl DroppedWeapon {
    pub fn new(pos: Vec2, weapon: Weapon, ammo: u32, rotation: f32) -> Self {
        Self {
            pos,
            weapon,
            ammo,
            rotation,
        }
    }

    pub fn collider(&self) -> Rect {
        Rect::new(
            self.pos.x - DROPPED_WEAPON_WIDTH / 2.0,
            self.pos.y - DROPPED_WEAPON_HEIGHT / 2.0,
            DROPPED_WEAPON_WIDTH,
            DROPPED_WEAPON_HEIGHT,
        )
    }

    pub fn draw(&self, assets: &Assets) {
        let sprite_idx = match self.weapon {
            Weapon::Pipe => PIPE_IDX,
            Weapon::Knife => KNIFE_IDX,
            Weapon::Pistol => PISTOL_IDX,
            Weapon::Rifle => RIFLE_IDX,
            Weapon::Shotgun => SHOTGUN_IDX,
            _ => return,
        };

        let scaled_size = SPRITE_SIZE * DROPPED_WEAPON_SCALE;

        draw_texture_ex(
            &assets.weapons,
            self.pos.x - scaled_size / 2.0,
            self.pos.y - scaled_size / 2.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(scaled_size, scaled_size)),
                source: Some(Rect::new(
                    sprite_idx * SPRITE_SIZE,
                    0.0,
                    SPRITE_SIZE,
                    SPRITE_SIZE,
                )),
                rotation: self.rotation,
                pivot: Some(self.pos),
                ..Default::default()
            },
        );
    }
}
