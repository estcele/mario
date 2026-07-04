use mario::entities::coin::Coin;
use mario::entities::tile_event::on_head_hit_mario;
use mario::level::{Level, Tile};

#[test]
fn head_hit_question_spawns_coin_and_replaces_with_brick() {
    let mut lvl = Level::from_ascii(&[b".?."]);
    let coin = on_head_hit_mario(&mut lvl, 1, 0).expect("coin");
    assert_eq!(lvl.tile_at(1, 0), Tile::Brick);
    assert!(matches!(coin, Coin { .. }));
}

#[test]
fn second_hit_does_not_spawn() {
    let mut lvl = Level::from_ascii(&[b".?."]);
    on_head_hit_mario(&mut lvl, 1, 0);
    assert!(on_head_hit_mario(&mut lvl, 1, 0).is_none());
}