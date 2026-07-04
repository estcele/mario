# level-data Specification

## Purpose
TBD - created by archiving change super-mario-mvp-demo. Update Purpose after archive.
## Requirements
### Requirement: Single hand-authored starting area
The system SHALL define exactly one playable level as a constant ASCII grid in `src/level.rs`, representing a starting area of approximately 200 columns x 14 rows.

#### Scenario: Grid loads at startup
- **WHEN** the game starts
- **THEN** the level SHALL be parsed from the constant grid and tiles SHALL be spawned into the world

#### Scenario: Tile characters
- **WHEN** the parser reads a cell
- **THEN** '.' SHALL mean empty, 'G' SHALL mean ground, 'B' SHALL mean brick, '?' SHALL mean question, 'P' SHALL mean pipe

### Requirement: Level bounds clamping
The system SHALL prevent Mario and enemies from leaving the level horizontally or falling below the kill plane.

#### Scenario: Kill plane below level
- **WHEN** an entity's y exceeds KILL_Y
- **THEN** the entity SHALL trigger Mario death (if Mario) or be removed (if Goomba)

