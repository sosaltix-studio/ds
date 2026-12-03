use crate::lighting::{
    Light, MAP_STATIC_LIGHT_COLOR, MAP_STATIC_LIGHT_FLICKER, MAP_STATIC_LIGHT_INTENSITY,
    MAP_STATIC_LIGHT_RADIUS, lamp,
};
use macroquad::prelude::*;
use serde::Deserialize;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MapId {
    House = 0,
    Level1_1 = 1,
}

// Минимум данных из Tiled, которые нужны игре: коллизии и источники света.
#[derive(Default, Deserialize)]
struct TiledMap {
    #[serde(default)]
    layers: Vec<TiledLayer>,
}

#[derive(Default, Deserialize)]
struct TiledLayer {
    #[serde(default)]
    name: String,
    #[serde(default)]
    data: Vec<u64>,
}

struct MapConfig {
    json_str: &'static str,
    texture_bytes: &'static [u8],
    width: usize,
    height: usize,
    tile_w: f32,
    tile_h: f32,
}

pub struct TilemapManager {
    bg_texture: Texture2D,
    map_rect: Rect,
    collision_grid: Box<[bool]>,
    cost_map: Vec<u16>,
    grid_width: usize,
    grid_height: usize,
    inv_cell_w: f32,
    inv_cell_h: f32,
    pub static_lights: Vec<Light>,
}

const PATH_NEIGHBORS: [(isize, isize, u32); 8] = [
    (-1, 0, 10),
    (1, 0, 10),
    (0, -1, 10),
    (0, 1, 10),
    (-1, -1, 14),
    (1, -1, 14),
    (-1, 1, 14),
    (1, 1, 14),
];

fn path_heuristic(x: usize, y: usize, goal_x: usize, goal_y: usize) -> u32 {
    let dx = x.abs_diff(goal_x) as u32;
    let dy = y.abs_diff(goal_y) as u32;
    10 * dx.max(dy) + 4 * dx.min(dy)
}

impl TilemapManager {
    fn load(config: &MapConfig, scale: f32) -> Self {
        let bg_texture = Texture2D::from_file_with_format(config.texture_bytes, None);
        bg_texture.set_filter(FilterMode::Nearest);

        let map_w = config.width as f32 * config.tile_w * scale;
        let map_h = config.height as f32 * config.tile_h * scale;
        let map_rect = Rect::new(0.0, 0.0, map_w, map_h);

        let inv_cell_w = 1.0 / (config.tile_w * scale);
        let inv_cell_h = 1.0 / (config.tile_h * scale);

        let grid_len = config.width * config.height;
        let mut collision_grid = vec![false; grid_len];

        // Карта разбирается один раз: коллизии и источники света берутся
        // из одного и того же дерева JSON.
        let tiled_map: TiledMap = serde_json::from_str(config.json_str).unwrap_or_default();

        for layer in &tiled_map.layers {
            if layer.name != "Collisions" {
                continue;
            }
            for (index, &tile_id) in layer.data.iter().enumerate() {
                if tile_id != 0 && index < grid_len {
                    collision_grid[index] = true;
                }
            }
        }

        let mut cost_map = vec![1u16; grid_len];
        for y in 0..config.height {
            for x in 0..config.width {
                let idx = y * config.width + x;

                if collision_grid[idx] {
                    cost_map[idx] = u16::MAX;
                    continue;
                }

                let mut is_near_wall = false;
                for dx in -1..=1 {
                    for dy in -1..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let nx = x as isize + dx;
                        let ny = y as isize + dy;

                        if nx >= 0
                            && nx < config.width as isize
                            && ny >= 0
                            && ny < config.height as isize
                        {
                            let n_idx = (ny as usize) * config.width + (nx as usize);
                            if collision_grid[n_idx] {
                                is_near_wall = true;
                                break;
                            }
                        }
                    }
                    if is_near_wall {
                        break;
                    }
                }

                if is_near_wall {
                    cost_map[idx] = 2;
                }
            }
        }

        let mut static_lights: Vec<Light> = Vec::new();
        for layer in &tiled_map.layers {
            let name = layer.name.as_str();
            if name.eq_ignore_ascii_case("Lighting") || name.eq_ignore_ascii_case("Lights") {
                for (index, &tile_id) in layer.data.iter().enumerate() {
                    if tile_id != 0 && index < grid_len {
                        let x = index % config.width;
                        let y = index / config.width;
                        let pos_x = (x as f32 + 0.5) * config.tile_w * scale;
                        let pos_y = (y as f32 + 0.5) * config.tile_h * scale;
                        static_lights.push(lamp(
                            Vec2::new(pos_x, pos_y),
                            MAP_STATIC_LIGHT_RADIUS,
                            MAP_STATIC_LIGHT_COLOR,
                            MAP_STATIC_LIGHT_INTENSITY,
                            MAP_STATIC_LIGHT_FLICKER,
                        ));
                    }
                }
            }
        }

        Self {
            bg_texture,
            map_rect,
            collision_grid: collision_grid.into_boxed_slice(),
            cost_map,
            grid_width: config.width,
            grid_height: config.height,
            inv_cell_w,
            inv_cell_h,
            static_lights,
        }
    }

    pub fn tile_of(&self, world_pos: Vec2) -> (usize, usize) {
        if self.grid_width == 0 || self.grid_height == 0 {
            return (0, 0);
        }

        let x = ((world_pos.x * self.inv_cell_w) as usize).clamp(0, self.grid_width - 1);
        let y = ((world_pos.y * self.inv_cell_h) as usize).clamp(0, self.grid_height - 1);
        (x, y)
    }

    fn tile_center(&self, x: usize, y: usize) -> Vec2 {
        vec2(
            (x as f32 + 0.5) / self.inv_cell_w,
            (y as f32 + 0.5) / self.inv_cell_h,
        )
    }

    pub fn find_path(&self, start: Vec2, goal: Vec2) -> Vec<Vec2> {
        if self.collision_grid.is_empty() {
            return Vec::new();
        }

        let (start_x, start_y) = self.tile_of(start);
        let (mut goal_x, mut goal_y) = self.tile_of(goal);

        if self.collision_grid[goal_y * self.grid_width + goal_x] {
            match self.nearest_walkable(goal_x, goal_y) {
                Some((x, y)) => {
                    goal_x = x;
                    goal_y = y;
                }
                None => return Vec::new(),
            }
        }

        let start_idx = start_y * self.grid_width + start_x;
        let goal_idx = goal_y * self.grid_width + goal_x;
        if start_idx == goal_idx {
            return Vec::new();
        }

        let grid_len = self.collision_grid.len();
        let mut g_score = vec![u32::MAX; grid_len];
        let mut came_from = vec![u32::MAX; grid_len];
        let mut closed = vec![false; grid_len];
        let mut heap = BinaryHeap::new();

        g_score[start_idx] = 0;
        heap.push(Reverse((
            path_heuristic(start_x, start_y, goal_x, goal_y),
            start_idx,
        )));

        while let Some(Reverse((_, idx))) = heap.pop() {
            if closed[idx] {
                continue;
            }
            closed[idx] = true;

            if idx == goal_idx {
                break;
            }

            let x = idx % self.grid_width;
            let y = idx / self.grid_width;

            for (dx, dy, move_cost) in PATH_NEIGHBORS {
                let nx = x as isize + dx;
                let ny = y as isize + dy;
                if nx < 0
                    || nx >= self.grid_width as isize
                    || ny < 0
                    || ny >= self.grid_height as isize
                {
                    continue;
                }

                let nx = nx as usize;
                let ny = ny as usize;

                if dx != 0 && dy != 0 {
                    let side_x = y * self.grid_width + nx;
                    let side_y = ny * self.grid_width + x;
                    if self.collision_grid[side_x] || self.collision_grid[side_y] {
                        continue;
                    }
                }

                let n_idx = ny * self.grid_width + nx;
                let tile_cost = self.cost_map[n_idx];
                if tile_cost == u16::MAX {
                    continue;
                }

                let new_g = g_score[idx].saturating_add(tile_cost as u32 * move_cost);
                if new_g < g_score[n_idx] {
                    g_score[n_idx] = new_g;
                    came_from[n_idx] = idx as u32;
                    let f = new_g.saturating_add(path_heuristic(nx, ny, goal_x, goal_y));
                    heap.push(Reverse((f, n_idx)));
                }
            }
        }

        if came_from[goal_idx] == u32::MAX {
            return Vec::new();
        }

        let mut cells = Vec::new();
        let mut current = goal_idx;
        while current != start_idx {
            cells.push(current);
            current = came_from[current] as usize;
        }
        cells.reverse();

        cells
            .into_iter()
            .map(|idx| {
                let x = idx % self.grid_width;
                let y = idx / self.grid_width;
                self.tile_center(x, y)
            })
            .collect()
    }

    fn nearest_walkable(&self, x: usize, y: usize) -> Option<(usize, usize)> {
        for radius in 1..=4isize {
            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    if dx.abs() != radius && dy.abs() != radius {
                        continue;
                    }

                    let nx = x as isize + dx;
                    let ny = y as isize + dy;
                    if nx < 0
                        || nx >= self.grid_width as isize
                        || ny < 0
                        || ny >= self.grid_height as isize
                    {
                        continue;
                    }

                    let nx = nx as usize;
                    let ny = ny as usize;
                    if !self.collision_grid[ny * self.grid_width + nx] {
                        return Some((nx, ny));
                    }
                }
            }
        }
        None
    }

    pub fn has_clear_path(&self, start: Vec2, end: Vec2, half_extents: Vec2) -> bool {
        if self.collision_grid.is_empty() {
            return true;
        }

        let dir = end - start;
        let dist = dir.length();
        if dist < 0.001 {
            return true;
        }

        let steps = (dist / 6.0).ceil() as usize;
        let step = dir / steps as f32;
        let mut pos = start;

        for i in 0..=steps {
            let rect = Rect::new(
                pos.x - half_extents.x,
                pos.y - half_extents.y,
                half_extents.x * 2.0,
                half_extents.y * 2.0,
            );
            if self.check_collision(rect) {
                return false;
            }
            if i < steps {
                pos += step;
            }
        }

        true
    }

    pub fn check_collision(&self, entity_rect: Rect) -> bool {
        if self.collision_grid.is_empty() {
            return false;
        }

        let min_x = (entity_rect.x * self.inv_cell_w).floor() as i32;
        let max_x = ((entity_rect.x + entity_rect.w) * self.inv_cell_w).floor() as i32;
        let min_y = (entity_rect.y * self.inv_cell_h).floor() as i32;
        let max_y = ((entity_rect.y + entity_rect.h) * self.inv_cell_h).floor() as i32;

        if max_x < 0
            || min_x >= self.grid_width as i32
            || max_y < 0
            || min_y >= self.grid_height as i32
        {
            return false;
        }

        let min_x = min_x.max(0) as usize;
        let max_x = (max_x as usize).min(self.grid_width - 1);
        let min_y = min_y.max(0) as usize;
        let max_y = (max_y as usize).min(self.grid_height - 1);

        for y in min_y..=max_y {
            let row_offset = y * self.grid_width;
            for x in min_x..=max_x {
                if self.collision_grid[row_offset + x] {
                    return true;
                }
            }
        }
        false
    }

    pub fn bounds(&self) -> Rect {
        self.map_rect
    }

    pub fn draw(&self) {
        draw_texture_ex(
            &self.bg_texture,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(self.map_rect.w, self.map_rect.h)),
                ..Default::default()
            },
        );
    }

    pub fn has_line_of_sight(&self, start: Vec2, end: Vec2) -> bool {
        if self.collision_grid.is_empty() {
            return true;
        }

        let dir = end - start;
        let dist = dir.length();
        if dist < 0.001 {
            return true;
        }

        let step_size = 8.0;
        let steps = (dist / step_size).ceil() as usize;
        let step_vec = dir / (steps as f32);

        let mut current_pos = start;
        for _ in 0..steps {
            current_pos += step_vec;

            let x = (current_pos.x * self.inv_cell_w) as i32;
            let y = (current_pos.y * self.inv_cell_h) as i32;

            if x < 0 || x >= self.grid_width as i32 || y < 0 || y >= self.grid_height as i32 {
                return false;
            }

            let idx = (y as usize) * self.grid_width + (x as usize);
            if self.collision_grid[idx] {
                return false;
            }
        }

        true
    }
}

pub struct WorldManager {
    maps: [TilemapManager; 2],
    pub current_map: MapId,
}

const CONFIGS: [MapConfig; 2] = [
    MapConfig {
        json_str: include_str!("../assets/maps/house.json"),
        texture_bytes: include_bytes!("../assets/maps/house.png"),
        width: 20,
        height: 20,
        tile_w: 16.0,
        tile_h: 16.0,
    },
    MapConfig {
        json_str: include_str!("../assets/maps/level1_1.json"),
        texture_bytes: include_bytes!("../assets/maps/level1_1.png"),
        width: 60,
        height: 30,
        tile_w: 16.0,
        tile_h: 16.0,
    },
];

impl WorldManager {
    pub fn init(scale: f32) -> Self {
        // Обе карты грузятся на старте: переход между локациями не должен
        // декодировать текстуру и разбирать JSON посреди игры.
        Self {
            maps: [
                TilemapManager::load(&CONFIGS[0], scale),
                TilemapManager::load(&CONFIGS[1], scale),
            ],
            current_map: MapId::House,
        }
    }

    pub fn switch_to(&mut self, map_id: MapId) {
        self.current_map = map_id;
    }

    pub fn get_active(&self) -> &TilemapManager {
        &self.maps[self.current_map as usize]
    }

    pub fn draw(&self) {
        let active_map = self.get_active();
        active_map.draw();
    }
}
