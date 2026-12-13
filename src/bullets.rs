use crate::config::{BULLET_HEIGHT, BULLET_LIFETIME, BULLET_SPEED, BULLET_STEP_SIZE, BULLET_WIDTH};
use crate::entity::DeathCause;
use crate::scene::Scene;
use macroquad::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bullet {
    pub pos: Vec2,
    pub dir: Vec2,
    pub speed: f32,
    pub lifetime: f32,
    pub owner: BulletOwner,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BulletOwner {
    Player,
    Enemy,
}

impl Bullet {
    pub fn new(pos: Vec2, dir: Vec2, owner: BulletOwner) -> Self {
        Self {
            pos,
            dir: dir.normalize_or_zero(),
            speed: BULLET_SPEED,
            lifetime: BULLET_LIFETIME,
            owner,
        }
    }

    pub fn collider(&self) -> Rect {
        Rect::new(
            self.pos.x - BULLET_WIDTH / 2.0,
            self.pos.y - BULLET_HEIGHT / 2.0,
            BULLET_WIDTH,
            BULLET_HEIGHT,
        )
    }

    pub fn draw(&self) {
        draw_circle(self.pos.x, self.pos.y, 2.0, YELLOW);
    }

    // Пуля с трассером — используется во время замедления времени
    pub fn draw_traced(&self, trail_len: f32, intensity: f32) {
        let tail = self.pos - self.dir * trail_len;

        draw_line(
            tail.x,
            tail.y,
            self.pos.x,
            self.pos.y,
            2.0,
            Color::new(1.0, 0.88, 0.45, 0.6 * intensity),
        );

        self.draw();
    }
}

pub fn update_bullets(scene: &mut Scene, game_dt: f32) {
    let active_map = scene.world_manager.get_active();
    let map_bounds = active_map.bounds();

    scene.bullets.retain_mut(|bullet| {
        bullet.lifetime -= game_dt;
        if bullet.lifetime <= 0.0 {
            return false;
        }

        let total_move = bullet.dir * bullet.speed * game_dt;
        let dist = total_move.length();

        let steps = (dist / BULLET_STEP_SIZE).ceil().max(1.0) as usize;
        let step_vec = total_move / (steps as f32);

        for _ in 0..steps {
            bullet.pos += step_vec;

            if !map_bounds.contains(bullet.pos) {
                return false;
            }

            if active_map.check_collision(bullet.collider()) {
                return false;
            }

            match bullet.owner {
                BulletOwner::Player => {
                    for enemy in scene.enemies.iter_mut() {
                        if !enemy.char.is_dead
                            && !enemy.char.knock.is_active()
                            && bullet
                                .collider()
                                .overlaps(&enemy.char.get_damage_collider())
                        {
                            enemy.die(&mut scene.dropped_weapons, DeathCause::Firearm);
                            return false;
                        }
                    }
                }
                BulletOwner::Enemy => {
                    if !scene.player.char.is_dead
                        && bullet
                            .collider()
                            .overlaps(&scene.player.char.get_damage_collider())
                    {
                        scene
                            .player
                            .die(&mut scene.dropped_weapons, DeathCause::Firearm);
                        return false;
                    }
                }
            }
        }

        true
    });
}
