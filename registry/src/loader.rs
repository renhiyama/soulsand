//! Registry loader from JSON manifest.

use crate::block::BlockState;
use crate::registry::{Registry, RegistryBuilder, RegistryError};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Entry in a registry manifest.
#[derive(Debug, Clone, Deserialize)]
pub struct ManifestEntry {
    /// Entry ID (numeric).
    pub id: u32,
    /// Entry key (e.g., "minecraft:stone").
    pub key: String,
    /// Entry type.
    #[serde(default)]
    pub r#type: String,
    /// Additional properties.
    #[serde(default)]
    pub properties: BTreeMap<String, serde_json::Value>,
}

/// Block-specific manifest entry.
#[derive(Debug, Clone, Deserialize)]
pub struct BlockManifestEntry {
    /// Block state ID.
    pub id: u32,
    /// Block type ID.
    pub block_id: u32,
    /// Block name.
    pub name: String,
    /// Block properties.
    #[serde(default)]
    pub properties: BTreeMap<String, String>,
    /// Whether solid.
    #[serde(default = "default_solid")]
    pub is_solid: bool,
    /// Whether transparent.
    #[serde(default)]
    pub is_transparent: bool,
    /// Hardness.
    #[serde(default = "default_hardness")]
    pub hardness: f32,
    /// Blast resistance.
    #[serde(default = "default_blast_resistance")]
    pub blast_resistance: f32,
    /// Light level.
    #[serde(default)]
    pub light_level: u8,
}

fn default_solid() -> bool {
    true
}

fn default_hardness() -> f32 {
    1.0
}

fn default_blast_resistance() -> f32 {
    1.0
}

/// Full registry manifest.
#[derive(Debug, Clone, Deserialize)]
pub struct RegistryManifest {
    /// Manifest version.
    pub version: String,
    /// Minecraft version this manifest is for.
    pub minecraft_version: String,
    /// Block entries.
    #[serde(default)]
    pub blocks: Vec<BlockManifestEntry>,
    /// Generic entries.
    #[serde(default)]
    pub entries: Vec<ManifestEntry>,
}

impl RegistryManifest {
    /// Load a manifest from a file.
    pub fn load_from_path<P: AsRef<Path>>(path: P) -> Result<Self, RegistryError> {
        let content = fs::read_to_string(path.as_ref())?;
        let manifest: Self = serde_json::from_str(&content)?;
        Ok(manifest)
    }

    /// Load a manifest from a string.
    pub fn load_from_str(content: &str) -> Result<Self, RegistryError> {
        let manifest: Self = serde_json::from_str(content)?;
        Ok(manifest)
    }
}

/// Registry loader for loading registries from manifests.
pub struct RegistryLoader;

impl RegistryLoader {
    /// Load block registry from a manifest.
    pub fn load_blocks(manifest: &RegistryManifest) -> Registry<BlockState> {
        let mut builder = RegistryBuilder::new("blocks");

        for entry in &manifest.blocks {
            let mut block = BlockState::new(
                entry.id,
                entry.block_id,
                entry.name.clone(),
                entry.properties.clone(),
            )
            .with_solid(entry.is_solid)
            .with_transparent(entry.is_transparent);

            // Set collision shape based on properties
            if !entry.is_solid {
                use crate::block::CollisionShape;
                block = block.with_collision_shape(CollisionShape::Empty);
            }

            builder = builder.insert_with_id(entry.id, entry.name.clone(), block);
        }

        builder.build()
    }

    /// Load a generic string registry from manifest entries.
    pub fn load_string_registry(name: &'static str, entries: &[ManifestEntry]) -> Registry<String> {
        let mut builder = RegistryBuilder::new(name);

        for entry in entries {
            let value = entry
                .properties
                .get("value")
                .and_then(|v| v.as_str())
                .unwrap_or(&entry.key)
                .to_string();
            builder = builder.insert_with_id(entry.id, entry.key.clone(), value);
        }

        builder.build()
    }

    /// Create a minimal default manifest for testing.
    pub fn create_default_manifest() -> RegistryManifest {
        let mut blocks = Vec::new();

        // Air
        blocks.push(BlockManifestEntry {
            id: 0,
            block_id: 0,
            name: "minecraft:air".to_string(),
            properties: BTreeMap::new(),
            is_solid: false,
            is_transparent: true,
            hardness: 0.0,
            blast_resistance: 0.0,
            light_level: 0,
        });

        // Stone
        let stone_props = BTreeMap::new();
        blocks.push(BlockManifestEntry {
            id: 1,
            block_id: 1,
            name: "minecraft:stone".to_string(),
            properties: stone_props,
            is_solid: true,
            is_transparent: false,
            hardness: 1.5,
            blast_resistance: 6.0,
            light_level: 0,
        });

        // Grass Block
        let mut grass_props = BTreeMap::new();
        grass_props.insert("snowy".to_string(), "false".to_string());
        blocks.push(BlockManifestEntry {
            id: 2,
            block_id: 2,
            name: "minecraft:grass_block".to_string(),
            properties: grass_props,
            is_solid: true,
            is_transparent: false,
            hardness: 0.6,
            blast_resistance: 0.6,
            light_level: 0,
        });

        RegistryManifest {
            version: "1.0".to_string(),
            minecraft_version: "1.21.11".to_string(),
            blocks,
            entries: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_manifest() {
        let manifest = RegistryLoader::create_default_manifest();

        assert_eq!(manifest.version, "1.0");
        assert_eq!(manifest.minecraft_version, "1.21.11");
        assert_eq!(manifest.blocks.len(), 3);

        let registry = RegistryLoader::load_blocks(&manifest);

        assert_eq!(registry.len(), 3);
        assert!(registry.contains("minecraft:air"));
        assert!(registry.contains("minecraft:stone"));
        assert!(registry.contains("minecraft:grass_block"));

        let air = registry.get("minecraft:air").unwrap();
        assert!(!air.is_solid);
        assert!(air.is_transparent);

        let stone = registry.get("minecraft:stone").unwrap();
        assert!(stone.is_solid);
        assert!(!stone.is_transparent);
    }

    #[test]
    fn test_manifest_from_json() {
        let json = r#"{
            "version": "1.0",
            "minecraft_version": "1.21.11",
            "blocks": [
                {
                    "id": 0,
                    "block_id": 0,
                    "name": "minecraft:air",
                    "is_solid": false,
                    "is_transparent": true
                }
            ],
            "entries": []
        }"#;

        let manifest = RegistryManifest::load_from_str(json).unwrap();
        assert_eq!(manifest.blocks.len(), 1);
        assert_eq!(manifest.blocks[0].name, "minecraft:air");
    }
}
