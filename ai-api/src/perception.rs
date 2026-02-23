//! World perception for AI agents.

use soulsand_registry::BlockState;
use soulsand_world::BlockPos;

/// Complete world perception snapshot.
#[derive(Debug, Clone)]
pub struct Perception {
    /// Current player position.
    pub player_pos: BlockPos,
    /// Player health (0-20).
    pub health: f32,
    /// Player hunger (0-20).
    pub hunger: f32,
    /// Nearby blocks within render distance.
    pub nearby_blocks: Vec<BlockPerception>,
    /// Nearby entities.
    pub nearby_entities: Vec<EntityPerception>,
    /// Current game time (ticks).
    pub game_time: u64,
    /// Current weather.
    pub weather: Weather,
}

impl Perception {
    /// Create a new empty perception.
    pub fn new(player_pos: BlockPos) -> Self {
        Self {
            player_pos,
            health: 20.0,
            hunger: 20.0,
            nearby_blocks: Vec::new(),
            nearby_entities: Vec::new(),
            game_time: 0,
            weather: Weather::Clear,
        }
    }
}

impl Default for Perception {
    fn default() -> Self {
        Self::new(BlockPos::ZERO)
    }
}

/// Perception of a single block.
#[derive(Debug, Clone)]
pub struct BlockPerception {
    /// Block position.
    pub pos: BlockPos,
    /// Block state ID.
    pub state_id: u32,
    /// Block name.
    pub name: String,
    /// Whether the block is solid.
    pub is_solid: bool,
    /// Whether the block is transparent.
    pub is_transparent: bool,
    /// Light level at this position.
    pub light_level: u8,
    /// Distance from player.
    pub distance: f32,
}

impl BlockPerception {
    /// Create from a block state.
    pub fn from_block_state(pos: BlockPos, state: &BlockState, distance: f32) -> Self {
        Self {
            pos,
            state_id: state.id,
            name: state.name.clone(),
            is_solid: state.is_solid,
            is_transparent: state.is_transparent,
            light_level: state.light_level,
            distance,
        }
    }
}

/// Perception of an entity.
#[derive(Debug, Clone)]
pub struct EntityPerception {
    /// Entity ID.
    pub id: i32,
    /// Entity type name.
    pub entity_type: String,
    /// Entity position.
    pub pos: BlockPos,
    /// Entity health.
    pub health: f32,
    /// Whether the entity is hostile.
    pub is_hostile: bool,
    /// Distance from player.
    pub distance: f32,
}

/// Weather condition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Weather {
    #[default]
    Clear,
    Rain,
    Thunder,
    Snow,
}

/// World perception helper for extracting relevant data.
pub struct WorldPerception;

impl WorldPerception {
    /// Extract block perceptions from world data.
    pub fn extract_blocks(
        _world: &soulsand_world::World,
        _center: BlockPos,
        _radius: i32,
    ) -> Vec<BlockPerception> {
        // TODO: Implement world scanning
        Vec::new()
    }

    /// Find the nearest block matching a predicate.
    pub fn find_nearest_block<F>(
        perceptions: &[BlockPerception],
        predicate: F,
    ) -> Option<&BlockPerception>
    where
        F: Fn(&BlockPerception) -> bool,
    {
        perceptions.iter().filter(|p| predicate(p)).min_by(|a, b| {
            a.distance
                .partial_cmp(&b.distance)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    }

    /// Get all solid blocks.
    pub fn get_solid_blocks(perceptions: &[BlockPerception]) -> Vec<&BlockPerception> {
        perceptions.iter().filter(|p| p.is_solid).collect()
    }

    /// Get all transparent blocks.
    pub fn get_transparent_blocks(perceptions: &[BlockPerception]) -> Vec<&BlockPerception> {
        perceptions.iter().filter(|p| p.is_transparent).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_perception_creation() {
        let pos = BlockPos::new(100, 64, 200);
        let perception = Perception::new(pos);

        assert_eq!(perception.player_pos, pos);
        assert_eq!(perception.health, 20.0);
        assert!(perception.nearby_blocks.is_empty());
    }

    #[test]
    fn test_block_perception() {
        use soulsand_registry::{BlockState, BlockStateProperties};
        use std::collections::BTreeMap;

        let mut props = BTreeMap::new();
        props.insert("facing".to_string(), "north".to_string());

        let state = BlockState::new(1, 1, "minecraft:stone".to_string(), props)
            .with_solid(true)
            .with_transparent(false);

        let pos = BlockPos::new(0, 64, 0);
        let perception = BlockPerception::from_block_state(pos, &state, 5.0);

        assert_eq!(perception.pos, pos);
        assert_eq!(perception.name, "minecraft:stone");
        assert!(perception.is_solid);
        assert!(!perception.is_transparent);
        assert_eq!(perception.distance, 5.0);
    }

    #[test]
    fn test_find_nearest_block() {
        let blocks = vec![
            BlockPerception {
                pos: BlockPos::new(10, 64, 10),
                state_id: 1,
                name: "minecraft:stone".to_string(),
                is_solid: true,
                is_transparent: false,
                light_level: 0,
                distance: 10.0,
            },
            BlockPerception {
                pos: BlockPos::new(5, 64, 5),
                state_id: 1,
                name: "minecraft:stone".to_string(),
                is_solid: true,
                is_transparent: false,
                light_level: 0,
                distance: 5.0,
            },
        ];

        let nearest = WorldPerception::find_nearest_block(&blocks, |p| p.is_solid);
        assert!(nearest.is_some());
        assert_eq!(nearest.unwrap().distance, 5.0);
    }
}
