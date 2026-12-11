use crate::dialogue::{DialogueLine, TEST_INTRO};
use crate::enemy::Enemy;
use crate::scene::Scene;
use crate::tilemap::MapId;
use crate::weapons::{DroppedWeapon, Weapon};
use macroquad::prelude::*;

#[derive(Clone)]
pub struct Level {
    pub map_id: MapId,
    // Имя трека из assets/music/<name>.ogg. None — музыка для локации не задана.
    pub music: Option<&'static str>,
    // Диалог, который запускается при входе на уровень (один раз за забег).
    pub intro_dialogue: Option<&'static [DialogueLine]>,
    pub player_start: Vec2,
    pub enemies: Vec<Enemy>,
    pub dropped_weapons: Vec<DroppedWeapon>,
    pub exit_trigger: Rect,
    pub next_map: Option<MapId>,
    pub next_player_pos: Vec2,
}

impl Level {
    pub fn get(map_id: MapId) -> Self {
        match map_id {
            MapId::House => Level {
                map_id: MapId::House,
                music: None, // TODO: Some("house")
                intro_dialogue: None,
                player_start: vec2(600.0, 600.0),
                enemies: vec![],
                dropped_weapons: vec![],
                exit_trigger: Rect::new(0.0, 0.0, 350.0, 50.0),
                next_map: Some(MapId::Level1_1),
                next_player_pos: vec2(88.0, 528.0),
            },
            MapId::Level1_1 => Level {
                map_id: MapId::Level1_1,
                music: None, // TODO: Some("level1")
                intro_dialogue: Some(TEST_INTRO),
                player_start: vec2(88.0, 528.0),
                enemies: vec![
                    Enemy::waiting(vec2(260.0, 528.0), Weapon::Pipe, vec2(-1.0, 0.0)),
                    Enemy::new(vec2(342.0, 900.0), Weapon::Fists, vec2(1.0, 0.0)),
                    Enemy::new(vec2(540.0, 360.0), Weapon::Knife, vec2(0.0, 1.0)),
                    Enemy::new(vec2(990.0, 220.0), Weapon::Shotgun, vec2(0.0, 0.0)),
                    Enemy::new(vec2(990.0, 855.0), Weapon::Pipe, vec2(1.0, 0.0)),
                    Enemy::new(vec2(1620.0, 108.0), Weapon::Knife, vec2(0.0, 1.0)),
                    Enemy::new(vec2(1440.0, 540.0), Weapon::Rifle, vec2(0.0, 0.0)),
                    Enemy::new(vec2(1950.0, 540.0), Weapon::Pistol, vec2(1.0, 0.0)),
                    Enemy::new(vec2(1890.0, 405.0), Weapon::Pipe, vec2(0.0, 0.0)),
                    Enemy::new(vec2(1890.0, 900.0), Weapon::Knife, vec2(0.0, 0.0)),
                ],
                dropped_weapons: vec![DroppedWeapon::new(vec2(250.0, 200.0), Weapon::Pipe, 0, 0.0)],
                exit_trigger: Rect::new(750.0, 100.0, 80.0, 80.0),
                next_map: Some(MapId::House),
                next_player_pos: vec2(91.0, 91.0),
            },
            /*
            MapId::Level1_2 => Level {
                map_id: MapId::Level1_2,
                player_start: vec2(88.0, 528.0),
                enemies: vec![
                    Enemy::new(vec2(300.0, 200.0), Weapon::Pistol, vec2(0.0, 1.0)),
                    Enemy::new(vec2(500.0, 200.0), Weapon::Pipe, vec2(-1.0, 0.0)),
                ],
                dropped_weapons: vec![],
                exit_trigger: Rect::new(80.0, 80.0, 80.0, 80.0),
                next_map: Some(MapId::Level2_1),
                next_player_pos: vec2(100.0, 100.0),
            },
            MapId::Level2_1 => Level {
                map_id: MapId::Level2_1,
                player_start: vec2(100.0, 100.0),
                enemies: vec![
                    Enemy::new(vec2(250.0, 150.0), Weapon::Pipe, vec2(-1.0, 0.0)),
                    Enemy::new(vec2(450.0, 250.0), Weapon::Pistol, vec2(0.0, -1.0)),
                ],
                dropped_weapons: vec![DroppedWeapon::new(
                    vec2(200.0, 150.0),
                    Weapon::Knife,
                    0,
                    0.0,
                )],
                exit_trigger: Rect::new(750.0, 100.0, 80.0, 80.0),
                next_map: Some(MapId::Level2_2),
                next_player_pos: vec2(100.0, 100.0),
            },
            MapId::Level2_2 => Level {
                map_id: MapId::Level2_2,
                player_start: vec2(100.0, 100.0),
                enemies: vec![
                    Enemy::new(vec2(300.0, 150.0), Weapon::Rifle, vec2(0.0, 1.0)),
                    Enemy::new(vec2(500.0, 300.0), Weapon::Pistol, vec2(-1.0, 0.0)),
                    Enemy::new(vec2(600.0, 150.0), Weapon::Rifle, vec2(-1.0, 0.0)),
                ],
                dropped_weapons: vec![],
                exit_trigger: Rect::new(80.0, 80.0, 80.0, 80.0),
                next_map: None,
                next_player_pos: vec2(0.0, 0.0),
            },
            */
        }
    }
}

pub fn handle_map_switch(scene: &mut Scene) {
    if scene
        .current_level
        .exit_trigger
        .contains(scene.player.char.pos)
        && !scene.player.is_executing
        && !scene.player.char.is_dead
    {
        if let Some(next_map) = scene.current_level.next_map {
            let target_pos = scene.current_level.next_player_pos;
            scene.current_level = Level::get(next_map);

            scene.world_manager.switch_to(scene.current_level.map_id);
            scene.player.char.pos = target_pos;
            scene.enemies = scene.current_level.enemies.clone();
            scene.dropped_weapons = scene.current_level.dropped_weapons.clone();
            scene.bullets.clear();
            scene.blood_pools.clear();
        }
    }
}
