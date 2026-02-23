//! World storage and management.

use crate::chunk::Chunk;
use crate::position::{BlockPos, ChunkPos};
use soulsand_registry::{BlockState, BlockStateId, Registry};
use std::collections::HashMap;

/// The world containing all chunks and block data.
#[derive(Debug)]
pub struct World {
    /// Chunks indexed by chunk position.
    chunks: HashMap<ChunkPos, Chunk>,
    /// Block state registry reference.
    block_registry: Registry<BlockState>,
    /// Default block state ID (air).
    default_block: BlockStateId,
    /// World spawn position.
    spawn: BlockPos,
    /// World seed.
    seed: i64,
    /// World name.
    name: String,
}

impl World {
    /// Create a new world with the given block registry.
    pub fn new(block_registry: Registry<BlockState>, name: String, seed: i64) -> Self {
        let default_block = block_registry
            .get("minecraft:air")
            .map(|b| b.id)
            .unwrap_or(0);

        Self {
            chunks: HashMap::new(),
            block_registry,
            default_block,
            spawn: BlockPos::ZERO,
            seed,
            name,
        }
    }

    /// Create a world with a default registry.
    pub fn with_default_registry(name: String, seed: i64) -> Self {
        use soulsand_registry::RegistryLoader;
        let manifest = RegistryLoader::create_default_manifest();
        let registry = RegistryLoader::load_blocks(&manifest);
        Self::new(registry, name, seed)
    }

    /// Get the block registry.
    pub fn block_registry(&self) -> &Registry<BlockState> {
        &self.block_registry
    }

    /// Get a chunk at the given position.
    pub fn get_chunk(&self, pos: ChunkPos) -> Option<&Chunk> {
        self.chunks.get(&pos)
    }

    /// Get a mutable chunk at the given position.
    pub fn get_chunk_mut(&mut self, pos: ChunkPos) -> Option<&mut Chunk> {
        self.chunks.get_mut(&pos)
    }

    /// Get or create a chunk at the given position.
    pub fn get_or_create_chunk(&mut self, pos: ChunkPos) -> &mut Chunk {
        self.chunks.entry(pos).or_insert_with(|| Chunk::new(pos))
    }

    /// Load or generate a chunk at the given position.
    pub fn load_chunk(&mut self, pos: ChunkPos) -> &Chunk {
        if !self.chunks.contains_key(&pos) {
            // Generate empty chunk for now
            self.chunks.insert(pos, Chunk::new(pos));
        }
        self.chunks.get(&pos).unwrap()
    }

    /// Unload a chunk at the given position.
    pub fn unload_chunk(&mut self, pos: ChunkPos) -> Option<Chunk> {
        self.chunks.remove(&pos)
    }

    /// Get block state ID at a block position.
    pub fn get_block_state_id(&self, pos: BlockPos) -> Option<BlockStateId> {
        let chunk_pos = pos.chunk_pos();
        let (local_x, _local_y, local_z) = pos.local_chunk_coords();

        self.chunks
            .get(&chunk_pos)
            .and_then(|chunk| chunk.get_block(local_x, pos.y, local_z))
    }

    /// Set block state ID at a block position.
    pub fn set_block_state_id(&mut self, pos: BlockPos, state_id: BlockStateId) {
        let chunk_pos = pos.chunk_pos();
        let (local_x, _, local_z) = pos.local_chunk_coords();

        let chunk = self.get_or_create_chunk(chunk_pos);
        chunk.set_block(local_x, pos.y, local_z, state_id);
    }

    /// Get block state at a block position.
    pub fn get_block(&self, pos: BlockPos) -> Option<&BlockState> {
        let state_id = self.get_block_state_id(pos)?;
        self.block_registry.get_by_id(state_id)
    }

    /// Set block by name.
    pub fn set_block_by_name(&mut self, pos: BlockPos, block_name: &str) -> bool {
        if let Some(block) = self.block_registry.get(block_name) {
            self.set_block_state_id(pos, block.id);
            true
        } else {
            false
        }
    }

    /// Get block state ID using block coordinates.
    pub fn get_block_at(&self, x: i32, y: i32, z: i32) -> Option<BlockStateId> {
        self.get_block_state_id(BlockPos::new(x, y, z))
    }

    /// Set block state ID using block coordinates.
    pub fn set_block_at(&mut self, x: i32, y: i32, z: i32, state_id: BlockStateId) {
        self.set_block_state_id(BlockPos::new(x, y, z), state_id);
    }

    /// Check if a chunk is loaded.
    pub fn is_chunk_loaded(&self, pos: ChunkPos) -> bool {
        self.chunks.contains_key(&pos)
    }

    /// Get all loaded chunk positions.
    pub fn loaded_chunks(&self) -> impl Iterator<Item = &ChunkPos> {
        self.chunks.keys()
    }

    /// Get the number of loaded chunks.
    pub fn loaded_chunk_count(&self) -> usize {
        self.chunks.len()
    }

    /// Get the world spawn position.
    pub fn spawn(&self) -> BlockPos {
        self.spawn
    }

    /// Set the world spawn position.
    pub fn set_spawn(&mut self, spawn: BlockPos) {
        self.spawn = spawn;
    }

    /// Get the world seed.
    pub fn seed(&self) -> i64 {
        self.seed
    }

    /// Get the world name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Get the default block state ID.
    pub fn default_block(&self) -> BlockStateId {
        self.default_block
    }

    /// Clear all chunks.
    pub fn clear(&mut self) {
        self.chunks.clear();
    }
}

impl Default for World {
    fn default() -> Self {
        Self::with_default_registry("world".to_string(), 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_world_block_access() {
        let mut world = World::default();

        // Set a block
        world.set_block_at(100, 64, 200, 1);

        // Get the block back
        assert_eq!(world.get_block_at(100, 64, 200), Some(1));

        // Different chunk
        world.set_block_at(300, 70, 400, 2);
        assert_eq!(world.get_block_at(300, 70, 400), Some(2));
    }

    #[test]
    fn test_world_chunk_management() {
        let mut world = World::default();

        let pos = ChunkPos::new(5, 10);
        assert!(!world.is_chunk_loaded(pos));

        world.load_chunk(pos);
        assert!(world.is_chunk_loaded(pos));

        world.unload_chunk(pos);
        assert!(!world.is_chunk_loaded(pos));
    }

    #[test]
    fn test_world_block_by_name() {
        let mut world = World::default();

        let result = world.set_block_by_name(BlockPos::new(0, 64, 0), "minecraft:stone");
        assert!(result);

        let block = world.get_block(BlockPos::new(0, 64, 0));
        assert!(block.is_some());
        assert_eq!(block.unwrap().name, "minecraft:stone");
    }
}
