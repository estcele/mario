# pickups-coins Specification

## Purpose
TBD - created by archiving change super-mario-mvp-demo. Update Purpose after archive.
## Requirements
### Requirement: Coin collectible increases score
The system SHALL spawn coins from question blocks and allow Mario to collect them by overlapping their AABB; each collected coin SHALL add 200 to the score and play a coin sound.

#### Scenario: Collect coin increases score
- **WHEN** Mario's AABB overlaps a coin
- **THEN** the coin SHALL be removed, score SHALL increase by 200, and a coin sound SHALL play

#### Scenario: Coin animation
- **WHEN** a coin is spawned from a question block
- **THEN** the coin SHALL rise a fixed distance over a fixed duration then be auto-collected

