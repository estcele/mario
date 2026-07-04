use mario::entities::goomba::{Goomba, GoombaState};
use mario::entities::mario::MARIO_H;
use mario::input::Input;
use mario::level::Level;
use mario::math::Vec2;
use mario::state::{Game, GameEvent};

fn open_field() -> Level {
    Level::from_ascii(&[
        b"..........",
        b"..........",
        b"..........",
        b"..........",
        b"..........",
        b"..........",
        b"..........",
        b"..........",
        b"..........",
        b"..........",
        b"..........",
        b"..........",
        b"GGGGGGGGGG",
    ])
}

#[test]
fn stomp_kills_goomba_and_increments_score() {
    let mut game = Game::new();
    game.level = open_field();
    game.goombas = vec![Goomba::spawn(Vec2::new(96.0, 11.0 * 16.0))];

    let ground_y = 11.0 * 16.0;
    game.mario = mario::entities::mario::Mario::spawn(Vec2::new(96.0, ground_y - MARIO_H));
    game.mario.vel = Vec2::new(0.0, 50.0);
    game.mario.grounded = false;

    let mut stomp_seen = false;
    let mut stomp_score = 0;
    for _ in 0..10 {
        game.update(&Input::new(), 1.0 / 60.0);
        if game.events.contains(&GameEvent::Stomp) {
            stomp_seen = true;
            stomp_score = game.score;
        }
    }

    assert!(stomp_seen, "expected Stomp event from above-the-goomba landing");
    assert_eq!(stomp_score, 100);
    assert_eq!(game.goombas[0].state, GoombaState::Squish);
}

#[test]
fn side_contact_kills_mario_with_lives_left_respawns() {
    let mut game = Game::new();
    game.level = open_field();
    game.goombas = vec![Goomba::spawn(Vec2::new(96.0, 11.0 * 16.0))];

    let ground_y = 11.0 * 16.0;
    let mario_y = ground_y - MARIO_H + 6.0;
    game.mario = mario::entities::mario::Mario::spawn(Vec2::new(90.0, mario_y));
    game.mario.vel = Vec2::new(0.0, 0.0);
    game.mario.grounded = true;
    game.mario.invuln_timer = 0.0;

    let initial_lives = game.lives;

    let mut observed_death_event = false;
    for _ in 0..240 {
        game.update(&Input::new(), 1.0 / 60.0);
        if game.events.contains(&GameEvent::Death) {
            observed_death_event = true;
        }
    }

    assert!(
        observed_death_event,
        "expected at least one GameEvent::Death emitted from side contact"
    );
    assert!(
        game.lives < initial_lives,
        "expected lives to decrement after side contact (was {}, now {})",
        initial_lives,
        game.lives
    );
    assert!(
        game.lives >= 1,
        "expected at least one life remaining (got {})",
        game.lives
    );
}