use crate::audio::AudioManager;
use crate::blood::BloodManager;
use crate::bullets::{Bullet, update_bullets};
use crate::config::SCALE;
use crate::enemy::{Enemy, alert_enemies};
use crate::input::GameInput;
use crate::level::{Level, pending_map_switch};
use crate::player::Player;
use crate::tilemap::{MapId, WorldManager};
use crate::time::TimeManager;
use crate::weapons::DroppedWeapon;
use macroquad::prelude::*;

pub struct Scene {
    pub world_manager: WorldManager,
    pub player: Player,
    pub enemies: Vec<Enemy>,
    pub bullets: Vec<Bullet>,
    pub dropped_weapons: Vec<DroppedWeapon>,
    pub current_level: Level,
    pub last_shot_pos: Option<Vec2>,
    pub blood_pools: BloodManager,
}

impl Scene {
    pub fn new() -> Self {
        Self {
            world_manager: WorldManager::init(SCALE),
            player: Player::new(),
            enemies: Vec::new(),
            bullets: Vec::new(),
            dropped_weapons: Vec::new(),
            current_level: Level::get(MapId::House),
            last_shot_pos: None,
            blood_pools: BloodManager::new(),
        }
    }

    pub fn restart(&mut self) {
        self.world_manager.switch_to(self.current_level.map_id);
        self.player.restart(self.current_level.player_start);
        self.enemies = self.current_level.enemies.clone();
        self.dropped_weapons = self.current_level.dropped_weapons.clone();
        self.bullets.clear();
        self.last_shot_pos = None;
        self.blood_pools.clear();
    }

    pub fn release_waiting_enemies(&mut self) {
        let player_pos = self.player.char.pos;
        for enemy in &mut self.enemies {
            enemy.release(player_pos);
        }
    }

    // Переносит игрока на следующую карту. Вызывается из Game в момент,
    // когда экран переключения локации полностью закрыт помехами.
    pub fn switch_map(&mut self, next_map: MapId) {
        let target_pos = self.current_level.next_player_pos;
        self.current_level = Level::get(next_map);

        self.world_manager.switch_to(self.current_level.map_id);
        self.player.char.pos = target_pos;
        self.enemies = self.current_level.enemies.clone();
        self.dropped_weapons = self.current_level.dropped_weapons.clone();
        self.bullets.clear();
        self.blood_pools.clear();
        self.last_shot_pos = None;
    }

    pub fn update(
        &mut self,
        time_manager: &TimeManager,
        input: &GameInput,
        audio_manager: &mut AudioManager,
    ) -> Option<MapId> {
        // borrow cheker соси хуй, я нихуя не могу по другому сделать блять, максимум высрать 2 струкстуры отдельные со ссылками на хуйню которая будет в функции передоваться
        self.player.update(
            input,
            time_manager,
            audio_manager,
            &mut self.enemies,
            &mut self.dropped_weapons,
            &self.world_manager,
            &mut self.bullets,
            &mut self.last_shot_pos,
        );

        update_bullets(self, time_manager.game_dt);

        for enemy in self.enemies.iter_mut() {
            enemy.update(
                time_manager.game_dt,
                audio_manager,
                &mut self.player,
                &self.world_manager,
                &mut self.dropped_weapons,
                &mut self.bullets,
            );
        }

        for enemy in &mut self.enemies {
            if enemy.char.is_dead && !enemy.blood_spawned {
                enemy.blood_spawned = true;
                self.blood_pools.spawn(enemy.char.pos);
            }
        }

        self.blood_pools.update(time_manager.game_dt);

        if let Some(shot_pos) = self.last_shot_pos.take() {
            alert_enemies(&mut self.enemies, shot_pos);
        }

        pending_map_switch(self)
    }
}
