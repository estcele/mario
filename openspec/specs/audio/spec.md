# audio Specification

## Purpose
TBD - created by archiving change super-mario-mvp-demo. Update Purpose after archive.
## Requirements
### Requirement: Background music loops during play
The system SHALL play a looping background music track from `assets/audio/bgm.ogg` whenever `AppState` is `Playing`, with volume 0.5, and stop it on `GameOver`.

#### Scenario: BGM starts on entering Playing
- **WHEN** `AppState` transitions to `Playing`
- **THEN** the BGM SHALL begin playing with looping enabled

#### Scenario: BGM stops on Game Over
- **WHEN** `AppState` transitions to `GameOver`
- **THEN** the BGM SHALL stop

### Requirement: Sound effects trigger on game events
The system SHALL play a distinct sound effect for jump, stomp, coin, and death events using sounds loaded from `assets/audio/`.

#### Scenario: Jump sound on takeoff
- **WHEN** Mario begins a jump from the ground
- **THEN** the jump sound SHALL play exactly once

#### Scenario: Stomp sound on killing Goomba
- **WHEN** a Goomba is removed by stomp
- **THEN** the stomp sound SHALL play exactly once

#### Scenario: Coin sound on collection
- **WHEN** a coin is collected by Mario or by question-block spawn
- **THEN** the coin sound SHALL play exactly once

#### Scenario: Death sound on losing a life
- **WHEN** Mario enters Dead state
- **THEN** the death sound SHALL play exactly once

