//! Position types for world coordinates.

/// Block position in world space.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlockPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl BlockPos {
    pub const ZERO: Self = Self { x: 0, y: 0, z: 0 };

    pub fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    /// Get the chunk position containing this block.
    pub fn chunk_pos(&self) -> ChunkPos {
        ChunkPos {
            x: self.x >> 4,
            z: self.z >> 4,
        }
    }

    /// Get the section position containing this block.
    pub fn section_pos(&self) -> SectionPos {
        SectionPos {
            x: self.x >> 4,
            y: self.y >> 4,
            z: self.z >> 4,
        }
    }

    /// Get local coordinates within a chunk (0-15).
    pub fn local_chunk_coords(&self) -> (usize, usize, usize) {
        (
            (self.x & 0xF) as usize,
            self.y as usize,
            (self.z & 0xF) as usize,
        )
    }

    /// Get local coordinates within a section (0-15).
    pub fn local_section_coords(&self) -> (usize, usize, usize) {
        (
            (self.x & 0xF) as usize,
            (self.y & 0xF) as usize,
            (self.z & 0xF) as usize,
        )
    }

    /// Offset this position.
    pub fn offset(&self, dx: i32, dy: i32, dz: i32) -> Self {
        Self {
            x: self.x + dx,
            y: self.y + dy,
            z: self.z + dz,
        }
    }

    /// Pack block position into a long (for network protocol).
    pub fn to_long(&self) -> i64 {
        let mut packed = 0i64;
        packed |= ((self.x & 0x3FFFFFF) as i64) << 38;
        packed |= ((self.z & 0x3FFFFFF) as i64) << 12;
        packed |= (self.y & 0xFFF) as i64;
        packed
    }

    /// Unpack block position from a long.
    pub fn from_long(packed: i64) -> Self {
        Self {
            x: (packed >> 38) as i32,
            y: (packed << 52 >> 52) as i32,
            z: (packed << 26 >> 38) as i32,
        }
    }
}

impl std::fmt::Display for BlockPos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {}, {})", self.x, self.y, self.z)
    }
}

/// Chunk position (X, Z coordinates).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChunkPos {
    pub x: i32,
    pub z: i32,
}

impl ChunkPos {
    pub const ZERO: Self = Self { x: 0, z: 0 };

    pub fn new(x: i32, z: i32) -> Self {
        Self { x, z }
    }

    /// Get the chunk index for HashMap storage.
    pub fn index(&self) -> u64 {
        // Use a simple hash combining x and z
        ((self.x as u64) << 32) | (self.z as u64 & 0xFFFFFFFF)
    }

    /// Pack chunk position into a long.
    pub fn to_long(&self) -> i64 {
        ((self.x as i64) << 32) | (self.z as i64 & 0xFFFFFFFF)
    }

    /// Unpack chunk position from a long.
    pub fn from_long(packed: i64) -> Self {
        Self {
            x: (packed >> 32) as i32,
            z: packed as i32,
        }
    }
}

impl std::fmt::Display for ChunkPos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.z)
    }
}

/// Section position (X, Y, Z coordinates).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SectionPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl SectionPos {
    pub const ZERO: Self = Self { x: 0, y: 0, z: 0 };

    pub fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    /// Get section Y from block Y.
    pub fn section_y(block_y: i32) -> i32 {
        block_y >> 4
    }

    /// Get minimum block Y for this section.
    pub fn min_block_y(&self) -> i32 {
        self.y << 4
    }

    /// Get maximum block Y for this section.
    pub fn max_block_y(&self) -> i32 {
        (self.y << 4) + 15
    }
}

impl std::fmt::Display for SectionPos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {}, {})", self.x, self.y, self.z)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_block_pos_chunk_coords() {
        let pos = BlockPos::new(100, 64, 200);
        let chunk = pos.chunk_pos();

        assert_eq!(chunk.x, 6); // 100 / 16 = 6
        assert_eq!(chunk.z, 12); // 200 / 16 = 12

        let (local_x, local_y, local_z) = pos.local_chunk_coords();
        assert_eq!(local_x, 4); // 100 % 16 = 4
        assert_eq!(local_y, 64);
        assert_eq!(local_z, 8); // 200 % 16 = 8
    }

    #[test]
    fn test_block_pos_long() {
        let pos = BlockPos::new(100, 64, 200);
        let packed = pos.to_long();
        let unpacked = BlockPos::from_long(packed);

        assert_eq!(pos, unpacked);
    }

    #[test]
    fn test_negative_coords() {
        let pos = BlockPos::new(-1, 0, -1);
        let chunk = pos.chunk_pos();

        assert_eq!(chunk.x, -1);
        assert_eq!(chunk.z, -1);
    }
}
