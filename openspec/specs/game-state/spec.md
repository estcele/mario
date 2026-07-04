# game-state Specification

## Purpose
TBD - created by archiving change super-mario-mvp-demo. Update Purpose after archive.
## Requirements
### Requirement: Top-level game state machine
The system SHALL maintain an `AppState` with at least the variants `Playing` and `GameOver`, and route update + render accordingly.

#### Scenario: Transition to GameOver on death
- **WHEN** Mario's lives reach 0
- **THEN** `AppState` SHALL transition to `GameOver` and a Game Over screen SHALL render

#### Scenario: Restart on R key
- **WHEN** the user presses R while in GameOver
- **THEN** the game SHALL reset Mario, enemies, coins, score and lives, and `AppState` SHALL return to `Playing`

### Requirement: Score and lives HUD
The system SHALL display score and remaining lives in the top-left corner of the canvas at all times during `Playing`.

#### Scenario: HUD reflects score change
- **WHEN** score changes
- **THEN** the next frame's HUD SHALL show the new score

#### Scenario: HUD reflects life loss
- **WHEN** Mario loses a life
- **THEN** the next frame's HUD SHALL show one fewer life icon

