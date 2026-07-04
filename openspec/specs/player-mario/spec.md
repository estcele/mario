# player-mario Specification

## Purpose
TBD - created by archiving change super-mario-mvp-demo. Update Purpose after archive.
## Requirements
### Requirement: Mario moves horizontally with acceleration
The system SHALL allow Mario to move left and right with acceleration toward the target direction and deceleration when no input is held, capped by MAX_RUN_SPEED.

#### Scenario: Accelerates while moving
- **WHEN** the player holds the right key
- **THEN** Mario's horizontal velocity SHALL increase by MOVE_ACCEL * dt each tick up to MAX_RUN_SPEED

#### Scenario: Decelerates when no input
- **WHEN** the player is not pressing any horizontal key
- **THEN** Mario's horizontal velocity SHALL decrease by FRICTION * dt each tick toward zero

#### Scenario: Faces movement direction
- **WHEN** Mario's horizontal velocity is positive
- **THEN** Mario's sprite SHALL be drawn facing right; when negative, facing left (mirrored)

### Requirement: Mario state machine
The system SHALL maintain a Mario state machine with states {Idle, Run, Jump, Fall, Dead} and transition according to input and physics events.

#### Scenario: Jump state on takeoff
- **WHEN** the player presses jump while Mario is in Idle or Run and grounded
- **THEN** Mario's state SHALL transition to Jump and vertical velocity SHALL be set to JUMP_VELOCITY

#### Scenario: Fall state when leaving ground
- **WHEN** Mario was grounded and a tick leaves grounded == false
- **THEN** Mario's state SHALL transition to Fall

#### Scenario: Dead state on damage
- **WHEN** Mario collides with a damaging entity from the side while alive
- **THEN** Mario's state SHALL transition to Dead and the game SHALL transition to GameOver (or respawn if lives remain)

