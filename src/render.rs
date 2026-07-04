use crate::entities::coin::CoinState;
use crate::entities::goomba::GoombaState;
use crate::entities::mario::MarioState;
use crate::level::{Tile, TILE_SIZE};
use crate::state::{AppState, Game};
use macroquad::prelude::*;

pub const INTERNAL_W: f32 = 320.0;
pub const INTERNAL_H: f32 = 192.0;

pub struct RenderResources {
    pub camera: Camera2D,
    pub tile_atlas: Texture2D,
    pub mario_sprite: Texture2D,
    pub goomba_sprite: Texture2D,
    pub coin_sprite: Texture2D,
    pub heart_sprite: Texture2D,
    pub bg_color: Color,
}

const ATLAS_BYTES: &[u8] = include_bytes!("../assets/sprites/atlas.png");
const MARIO_BYTES: &[u8] = include_bytes!("../assets/sprites/mario.png");
const GOOMBA_BYTES: &[u8] = include_bytes!("../assets/sprites/goomba.png");
const COIN_BYTES: &[u8] = include_bytes!("../assets/sprites/coin.png");
const HEART_BYTES: &[u8] = include_bytes!("../assets/sprites/heart.png");

pub async fn init_resources() -> RenderResources {
    let atlas = Texture2D::from_file_with_format(ATLAS_BYTES, None);
    atlas.set_filter(FilterMode::Nearest);
    let mario = Texture2D::from_file_with_format(MARIO_BYTES, None);
    mario.set_filter(FilterMode::Nearest);
    let goomba = Texture2D::from_file_with_format(GOOMBA_BYTES, None);
    goomba.set_filter(FilterMode::Nearest);
    let coin = Texture2D::from_file_with_format(COIN_BYTES, None);
    coin.set_filter(FilterMode::Nearest);
    let heart = Texture2D::from_file_with_format(HEART_BYTES, None);
    heart.set_filter(FilterMode::Nearest);
    RenderResources {
        camera: Camera2D::from_display_rect(Rect::new(0.0, 0.0, INTERNAL_W, INTERNAL_H)),
        tile_atlas: atlas,
        mario_sprite: mario,
        goomba_sprite: goomba,
        coin_sprite: coin,
        heart_sprite: heart,
        bg_color: Color::new(0.40, 0.65, 1.00, 1.0),
    }
}

pub fn draw_frame(game: &Game, res: &RenderResources) {
    set_camera(&res.camera);
    clear_background(res.bg_color);

    fn flip_y(y: f32, h: f32) -> f32 { INTERNAL_H - y - h }

    for row in 0..game.level.height as i32 {
        for col in 0..game.level.width as i32 {
            let tile = game.level.tile_at(col, row);
            if tile == Tile::Empty { continue; }
            let x = col as f32 * TILE_SIZE as f32 - game.camera_x;
            let y = flip_y(row as f32 * TILE_SIZE as f32, TILE_SIZE as f32);
            let color = match tile {
                Tile::Ground => Color::new(0.45, 0.30, 0.10, 1.0),
                Tile::Brick => Color::new(0.70, 0.40, 0.20, 1.0),
                Tile::Question => Color::new(0.95, 0.75, 0.10, 1.0),
                Tile::Pipe => Color::new(0.10, 0.65, 0.20, 1.0),
                Tile::Empty => continue,
            };
            draw_rectangle(x, y, TILE_SIZE as f32, TILE_SIZE as f32, color);
        }
    }

    for c in &game.coins {
        if c.state == CoinState::Collected { continue; }
        let x = c.rect.x - game.camera_x;
        let y = flip_y(c.rect.y, c.rect.h);
        draw_rectangle(x, y, c.rect.w, c.rect.h, Color::new(1.0, 0.85, 0.10, 1.0));
    }

    for g in &game.goombas {
        if g.state == GoombaState::Dead { continue; }
        let x = g.rect.x - game.camera_x;
        let y = flip_y(g.rect.y, g.rect.h);
        let color = if g.state == GoombaState::Squish { Color::new(0.4, 0.2, 0.1, 1.0) } else { Color::new(0.55, 0.30, 0.10, 1.0) };
        draw_rectangle(x, y, g.rect.w, g.rect.h, color);
    }

    let mx = game.mario.rect.x - game.camera_x;
    let my = flip_y(game.mario.rect.y, game.mario.rect.h);
    let mario_color = if game.mario.state == MarioState::Dead { Color::new(0.5, 0.5, 0.5, 1.0) } else { Color::new(0.95, 0.10, 0.10, 1.0) };
    draw_rectangle(mx, my, game.mario.rect.w, game.mario.rect.h, mario_color);

    set_default_camera();
    draw_text(&format!("SCORE {}", game.score), 8.0, 18.0, 18.0, WHITE);
    draw_text(&format!("LIVES {}", game.lives), 8.0, 36.0, 18.0, WHITE);

    if game.app_state == AppState::GameOver {
        let msg = "GAME OVER";
        let restart = "Press R to restart";
        let msg_w = measure_text(msg, None, 36, 1.0).width;
        let restart_w = measure_text(restart, None, 18, 1.0).width;
        draw_text(msg, (INTERNAL_W - msg_w) / 2.0, INTERNAL_H / 2.0 - 10.0, 36.0, RED);
        draw_text(restart, (INTERNAL_W - restart_w) / 2.0, INTERNAL_H / 2.0 + 20.0, 18.0, WHITE);
    }

    set_camera(&res.camera);
}