use crate::assets::Assets;
use crate::entity::*;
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
            Weapon::Rifle => 30,
            Weapon::Pistol => 12,
            Weapon::Shotgun => 6,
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
        Rect::new(self.pos.x - 45.0, self.pos.y - 45.0, 90.0, 90.0)
    }

    pub fn draw(&self, assets: &Assets) {
        let sprite_idx = match self.weapon {
            Weapon::Pipe => 0.0,
            Weapon::Knife => 1.0,
            Weapon::Pistol => 2.0,
            Weapon::Rifle => 3.0,
            Weapon::Shotgun => 4.0,
            _ => return,
        };

        let frame_size = 48.0;
        let scale = 2.4;
        let scaled_size = frame_size * scale;

        draw_texture_ex(
            &assets.weapons,
            self.pos.x - scaled_size / 2.0,
            self.pos.y - scaled_size / 2.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(scaled_size, scaled_size)),
                source: Some(Rect::new(
                    sprite_idx * frame_size,
                    0.0,
                    frame_size,
                    frame_size,
                )),
                rotation: self.rotation,
                pivot: Some(self.pos),
                ..Default::default()
            },
        );
    }
}
