# physics-and-collision Specification

## Purpose
TBD - created by archiving change super-mario-mvp-demo. Update Purpose after archive.
## Requirements
### Requirement: Gravity applies each tick
The system SHALL apply a downward gravitational acceleration to all entities with `affected_by_gravity = true` each logical tick.

#### Scenario: Free-fall velocity increases
- **WHEN** an entity is in the air and `affected_by_gravity` is true
- **THEN** its vertical velocity SHALL increase by GRAVITY * dt each tick

#### Scenario: Falling cap
- **WHEN** vertical velocity exceeds MAX_FALL_SPEED
- **THEN** velocity SHALL be clamped to MAX_FALL_SPEED

### Requirement: AABB axis-separated collision resolution
The system SHALL resolve collisions using axis-separated AABB scans: integrate horizontal motion first and resolve X overlap with solid tiles, then integrate vertical motion and resolve Y overlap.

#### Scenario: Horizontal collision stops motion
- **WHEN** an entity's horizontal motion would cause its AABB to overlap a solid tile
- **THEN** the entity SHALL be placed flush against the tile and its horizontal velocity SHALL be zeroed

#### Scenario: Landing on top of a tile
- **WHEN** an entity's downward motion would cause its AABB to overlap a solid tile from above
- **THEN** the entity SHALL be placed on top of the tile, vertical velocity zeroed, and the entity SHALL be marked `grounded = true`

#### Scenario: Hitting ceiling from below
- **WHEN** an entity's upward motion would cause its AABB to overlap a solid tile from below
- **THEN** the entity SHALL be placed flush below the tile and vertical velocity SHALL be zeroed

### Requirement: Variable-height jump
The system SHALL allow the player to start a jump with full jump velocity and cut the jump short when the jump button is released while still ascending, yielding a shorter arc.

#### Scenario: Full jump when button held
- **WHEN** the player presses jump while grounded and holds it
- **THEN** vertical velocity SHALL be set to JUMP_VELOCITY and the player SHALL ascend to JUMP_VELOCITY^2 / (2*GRAVITY) pixels

#### Scenario: Short jump when button released early
- **WHEN** the player releases jump while vertical velocity is positive and below half of JUMP_VELOCITY
- **THEN** vertical velocity SHALL be set to 0 immediately

### Requirement: Tile occupancy query
The system SHALL expose a pure function `is_solid_at(world_x, world_y) -> bool` that returns whether the tile at the given world position is solid (ground/brick/question/pipe), without mutating state.

#### Scenario: Returns true for ground tile
- **WHEN** the queried world position maps to a ground tile in the loaded level
- **THEN** `is_solid_at` SHALL return true

#### Scenario: Returns false for empty tile
- **WHEN** the queried world position maps to an empty cell
- **THEN** `is_solid_at` SHALL return false

