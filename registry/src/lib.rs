//! Registry system for Minecraft data.
//!
//! This crate provides dynamic registry loading from JSON manifests,
//! avoiding hardcoded enums for blocks, items, and other registry objects.

mod block;
mod loader;
mod registry;

pub use block::{BlockState, BlockStateProperties, CollisionShape};
pub use loader::{ManifestEntry, RegistryLoader};
pub use registry::{Registry, RegistryError, RegistryKey};

/// Block state ID type alias.
pub type BlockStateId = u32;
