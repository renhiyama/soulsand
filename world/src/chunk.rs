//! Chunk and section storage.

use crate::position::ChunkPos;
use soulsand_registry::BlockStateId;
use std::collections::HashMap;

/// Chunk dimensions.
pub const CHUNK_WIDTH: usize = 16;
pub const CHUNK_HEIGHT: usize = 384;
pub const SECTION_HEIGHT: usize = 16;
pub const BLOCKS_PER_SECTION: usize = CHUNK_WIDTH * SECTION_HEIGHT * CHUNK_WIDTH; // 4096

/// A chunk section containing block states.
///
/// Each section is 16x16x16 blocks. Block states are stored as IDs
/// in a compact array format.
#[derive(Debug, Clone)]
pub struct ChunkSection {
    /// Block state IDs stored in YZX order.
    /// Index = (y << 8) | (z << 4) | x
    block_states: [BlockStateId; BLOCKS_PER_SECTION],
    /// Sky light (4 bits per block, packed).
    sky_light: Option<[u8; 2048]>,
    /// Block light (4 bits per block, packed).
    block_light: Option<[u8; 2048]>,
}

impl ChunkSection {
    /// Create a new section filled with the given block state ID.
    pub fn new(fill_state: BlockStateId) -> Self {
        Self {
            block_states: [fill_state; BLOCKS_PER_SECTION],
            sky_light: None,
            block_light: None,
        }
    }

    /// Create an empty section (air).
    pub fn empty() -> Self {
        Self::new(0) // Air is typically ID 0
    }

    /// Get block state ID at local coordinates (0-15).
    pub fn get_block(&self, x: usize, y: usize, z: usize) -> BlockStateId {
        debug_assert!(x < CHUNK_WIDTH);
        debug_assert!(y < SECTION_HEIGHT);
        debug_assert!(z < CHUNK_WIDTH);

        let index = Self::index(x, y, z);
        self.block_states[index]
    }

    /// Set block state ID at local coordinates.
    pub fn set_block(&mut self, x: usize, y: usize, z: usize, state_id: BlockStateId) {
        debug_assert!(x < CHUNK_WIDTH);
        debug_assert!(y < SECTION_HEIGHT);
        debug_assert!(z < CHUNK_WIDTH);

        let index = Self::index(x, y, z);
        self.block_states[index] = state_id;
    }

    /// Get all block states in this section.
    pub fn block_states(&self) -> &[BlockStateId] {
        &self.block_states
    }

    /// Get mutable reference to all block states.
    pub fn block_states_mut(&mut self) -> &mut [BlockStateId] {
        &mut self.block_states
    }

    /// Calculate array index from local coordinates.
    #[inline]
    fn index(x: usize, y: usize, z: usize) -> usize {
        (y << 8) | (z << 4) | x
    }

    /// Check if section is empty (all air).
    pub fn is_empty(&self) -> bool {
        self.block_states.iter().all(|&id| id == 0)
    }

    /// Get sky light value at position (0-15).
    pub fn get_sky_light(&self, x: usize, y: usize, z: usize) -> Option<u8> {
        self.sky_light.map(|light| {
            let index = Self::light_index(x, y, z);
            let shift = (x + z * CHUNK_WIDTH + y * CHUNK_WIDTH * CHUNK_WIDTH) % 2 * 4;
            (light[index] >> shift) & 0xF
        })
    }

    /// Set sky light value at position (0-15).
    pub fn set_sky_light(&mut self, x: usize, y: usize, z: usize, value: u8) {
        let light = self.sky_light.get_or_insert([0u8; 2048]);
        let index = Self::light_index(x, y, z);
        let shift = (x + z * CHUNK_WIDTH + y * CHUNK_WIDTH * CHUNK_WIDTH) % 2 * 4;
        light[index] = (light[index] & !(0xF << shift)) | ((value & 0xF) << shift);
    }

    /// Calculate light array index.
    #[inline]
    fn light_index(x: usize, y: usize, z: usize) -> usize {
        (x >> 1) + (z >> 1) * 8 + (y >> 1) * 128
    }

    /// Enable sky light array.
    pub fn enable_sky_light(&mut self) {
        if self.sky_light.is_none() {
            self.sky_light = Some([0u8; 2048]);
        }
    }

    /// Enable block light array.
    pub fn enable_block_light(&mut self) {
        if self.block_light.is_none() {
            self.block_light = Some([0u8; 2048]);
        }
    }
}

impl Default for ChunkSection {
    fn default() -> Self {
        Self::empty()
    }
}

/// A full chunk containing multiple sections.
#[derive(Debug, Clone)]
pub struct Chunk {
    /// Chunk position.
    pub pos: ChunkPos,
    /// Sections indexed by section Y (relative to chunk).
    sections: HashMap<i32, ChunkSection>,
    /// Height maps (simplified).
    height_maps: HashMap<String, [i32; 256]>,
    /// Whether this chunk has been generated.
    pub generated: bool,
    /// Whether this chunk has been loaded.
    pub loaded: bool,
}

impl Chunk {
    /// Create a new chunk at the given position.
    pub fn new(pos: ChunkPos) -> Self {
        Self {
            pos,
            sections: HashMap::new(),
            height_maps: HashMap::new(),
            generated: false,
            loaded: true,
        }
    }

    /// Create a chunk filled with the given block state ID.
    pub fn filled(pos: ChunkPos, fill_state: BlockStateId) -> Self {
        let mut sections = HashMap::new();
        // Create sections from Y=0 to Y=23 (covering Y=-64 to Y=319)
        for y in 0..24 {
            sections.insert(y, ChunkSection::new(fill_state));
        }

        Self {
            pos,
            sections,
            height_maps: HashMap::new(),
            generated: true,
            loaded: true,
        }
    }

    /// Get a section by section Y coordinate.
    pub fn get_section(&self, section_y: i32) -> Option<&ChunkSection> {
        self.sections.get(&section_y)
    }

    /// Get a mutable section by section Y coordinate.
    pub fn get_section_mut(&mut self, section_y: i32) -> Option<&mut ChunkSection> {
        self.sections.get_mut(&section_y)
    }

    /// Get or create a section by section Y coordinate.
    pub fn get_or_create_section(&mut self, section_y: i32) -> &mut ChunkSection {
        self.sections
            .entry(section_y)
            .or_insert_with(ChunkSection::empty)
    }

    /// Get block state ID at block coordinates (0-15 for X/Z, absolute for Y).
    pub fn get_block(&self, x: usize, y: i32, z: usize) -> Option<BlockStateId> {
        if x >= CHUNK_WIDTH || z >= CHUNK_WIDTH {
            return None;
        }

        let section_y = y >> 4;
        let local_y = (y & 0xF) as usize;

        self.sections
            .get(&section_y)
            .map(|section| section.get_block(x, local_y, z))
    }

    /// Set block state ID at block coordinates.
    pub fn set_block(&mut self, x: usize, y: i32, z: usize, state_id: BlockStateId) {
        if x >= CHUNK_WIDTH || z >= CHUNK_WIDTH {
            return;
        }

        let section_y = y >> 4;
        let local_y = (y & 0xF) as usize;

        let section = self.get_or_create_section(section_y);
        section.set_block(x, local_y, z, state_id);
    }

    /// Get all sections in this chunk.
    pub fn sections(&self) -> &HashMap<i32, ChunkSection> {
        &self.sections
    }

    /// Get the minimum section Y.
    pub fn min_section_y(&self) -> i32 {
        self.sections.keys().min().copied().unwrap_or(0)
    }

    /// Get the maximum section Y.
    pub fn max_section_y(&self) -> i32 {
        self.sections.keys().max().copied().unwrap_or(23)
    }

    /// Set a height map.
    pub fn set_height_map(&mut self, name: String, data: [i32; 256]) {
        self.height_maps.insert(name, data);
    }

    /// Get a height map.
    pub fn get_height_map(&self, name: &str) -> Option<&[i32; 256]> {
        self.height_maps.get(name)
    }
}

impl Default for Chunk {
    fn default() -> Self {
        Self::new(ChunkPos::ZERO)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_section_block_access() {
        let mut section = ChunkSection::empty();

        section.set_block(5, 10, 7, 42);
        assert_eq!(section.get_block(5, 10, 7), 42);

        section.set_block(0, 0, 0, 1);
        section.set_block(15, 15, 15, 2);
        assert_eq!(section.get_block(0, 0, 0), 1);
        assert_eq!(section.get_block(15, 15, 15), 2);
    }

    #[test]
    fn test_chunk_section_access() {
        let mut chunk = Chunk::new(ChunkPos::new(0, 0));

        chunk.set_block(5, 64, 10, 100);
        assert_eq!(chunk.get_block(5, 64, 10), Some(100));

        // Different section
        chunk.set_block(5, 80, 10, 200);
        assert_eq!(chunk.get_block(5, 80, 10), Some(200));
    }

    #[test]
    fn test_filled_chunk() {
        let chunk = Chunk::filled(ChunkPos::ZERO, 1);

        assert_eq!(chunk.get_block(0, 0, 0), Some(1));
        assert_eq!(chunk.get_block(15, 300, 15), Some(1));
    }
}
