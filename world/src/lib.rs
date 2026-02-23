//! World management for Minecraft.
//!
//! Provides chunk storage, world access, and block state management.

mod chunk;
mod position;
mod world;

pub use chunk::{Chunk, ChunkSection};
pub use position::{BlockPos, ChunkPos, SectionPos};
pub use world::World;

/// World height constants.
pub const WORLD_HEIGHT: i32 = 384;
pub const WORLD_MIN_Y: i32 = -64;
pub const WORLD_MAX_Y: i32 = 320;
pub const SECTIONS_PER_CHUNK: i32 = WORLD_HEIGHT / 16;

/// Block state ID type.
pub type BlockStateId = u32;
