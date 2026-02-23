//! Block state definitions.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Collision shape placeholder for now.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum CollisionShape {
    /// No collision (air, tall grass, etc.)
    #[default]
    Empty,
    /// Full block collision
    FullBlock,
    /// Custom voxel shape (defined by bitset)
    Voxel {
        /// 64-bit bitset representing voxel occupancy
        /// Each bit represents a 1x1x1 sub-cube in a 4x4x4 grid
        data: u64,
    },
    /// Named predefined shape (slab, stairs, etc.)
    Predefined(&'static str),
}

impl CollisionShape {
    /// Check if this collision shape is empty.
    pub fn is_empty(&self) -> bool {
        matches!(self, CollisionShape::Empty)
    }

    /// Check if this collision shape is a full block.
    pub fn is_full_block(&self) -> bool {
        matches!(self, CollisionShape::FullBlock)
    }
}

/// Block state properties stored as a sorted map.
/// Using BTreeMap for deterministic ordering.
pub type BlockStateProperties = BTreeMap<String, String>;

/// A block state in the registry.
///
/// This is a registry-driven struct, not a hardcoded enum.
/// Block states are loaded dynamically from the registry manifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockState {
    /// Unique block state ID (network/palette ID).
    pub id: u32,

    /// Block type ID (groups states of the same block).
    pub block_id: u32,

    /// Block name (e.g., "minecraft:stone").
    pub name: String,

    /// Block state properties (e.g., "facing=north", "powered=true").
    #[serde(default)]
    pub properties: BlockStateProperties,

    /// Whether this block is solid (blocks movement).
    pub is_solid: bool,

    /// Whether this block is transparent (light passes through).
    pub is_transparent: bool,

    /// Collision shape for this block state.
    #[serde(skip)]
    pub collision_shape: CollisionShape,

    /// Hardness value (time to break).
    #[serde(default)]
    pub hardness: f32,

    /// Blast resistance.
    #[serde(default)]
    pub blast_resistance: f32,

    /// Light level emitted by this block.
    #[serde(default)]
    pub light_level: u8,

    /// Whether this block requires a tool to drop items.
    #[serde(default)]
    pub requires_tool: bool,

    /// Map color for maps.
    #[serde(default)]
    pub map_color: Option<String>,
}

impl BlockState {
    /// Create a new block state.
    pub fn new(id: u32, block_id: u32, name: String, properties: BlockStateProperties) -> Self {
        Self {
            id,
            block_id,
            name,
            properties,
            is_solid: true,
            is_transparent: false,
            collision_shape: CollisionShape::FullBlock,
            hardness: 1.0,
            blast_resistance: 1.0,
            light_level: 0,
            requires_tool: false,
            map_color: None,
        }
    }

    /// Create air block state.
    pub fn air() -> Self {
        Self {
            id: 0,
            block_id: 0,
            name: "minecraft:air".to_string(),
            properties: BTreeMap::new(),
            is_solid: false,
            is_transparent: true,
            collision_shape: CollisionShape::Empty,
            hardness: 0.0,
            blast_resistance: 0.0,
            light_level: 0,
            requires_tool: false,
            map_color: None,
        }
    }

    /// Get a property value.
    pub fn get_property(&self, key: &str) -> Option<&str> {
        self.properties.get(key).map(|s| s.as_str())
    }

    /// Check if this block state has a specific property value.
    pub fn has_property(&self, key: &str, value: &str) -> bool {
        self.properties.get(key).map(|s| s.as_str()) == Some(value)
    }

    /// Set the collision shape.
    pub fn with_collision_shape(mut self, shape: CollisionShape) -> Self {
        self.collision_shape = shape;
        self
    }

    /// Set solid flag.
    pub fn with_solid(mut self, solid: bool) -> Self {
        self.is_solid = solid;
        self
    }

    /// Set transparent flag.
    pub fn with_transparent(mut self, transparent: bool) -> Self {
        self.is_transparent = transparent;
        self
    }
}

impl Default for BlockState {
    fn default() -> Self {
        Self::air()
    }
}

impl PartialEq for BlockState {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for BlockState {}

impl std::hash::Hash for BlockState {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_block_state_creation() {
        let mut props = BTreeMap::new();
        props.insert("facing".to_string(), "north".to_string());

        let block = BlockState::new(1, 1, "minecraft:stone".to_string(), props);

        assert_eq!(block.id, 1);
        assert_eq!(block.block_id, 1);
        assert_eq!(block.name, "minecraft:stone");
        assert_eq!(block.get_property("facing"), Some("north"));
        assert!(block.is_solid);
        assert!(!block.is_transparent);
    }

    #[test]
    fn test_air_block() {
        let air = BlockState::air();

        assert_eq!(air.id, 0);
        assert!(!air.is_solid);
        assert!(air.is_transparent);
        assert!(air.collision_shape.is_empty());
    }
}
