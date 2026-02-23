//! Variable-length integer encoding for Minecraft protocol.

use bytes::{Buf, BufMut};
use thiserror::Error;

/// Maximum bytes for a VarInt
const MAX_VARINT_SIZE: usize = 5;
/// Maximum bytes for a VarLong
const MAX_VARLONG_SIZE: usize = 10;

/// Errors that can occur when encoding/decoding varints.
#[derive(Debug, Error)]
pub enum VarIntError {
    #[error("VarInt overflow")]
    Overflow,
    #[error("VarInt too large")]
    TooLarge,
    #[error("Unexpected end of buffer")]
    UnexpectedEof,
    #[error("Invalid varint encoding")]
    InvalidEncoding,
}

/// Variable-length integer (32-bit).
///
/// Minecraft uses a variable-length integer encoding where:
/// - Each byte has 7 bits of data and 1 continuation bit
/// - The continuation bit is set if more bytes follow
/// - Maximum of 5 bytes for a 32-bit integer
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VarInt(pub i32);

impl VarInt {
    /// Create a new VarInt.
    pub fn new(value: i32) -> Self {
        Self(value)
    }

    /// Get the inner value.
    pub fn get(&self) -> i32 {
        self.0
    }

    /// Read a VarInt from a buffer.
    pub fn read_from<B: Buf>(buf: &mut B) -> Result<Self, VarIntError> {
        let mut value: i32 = 0;
        let mut bytes_read = 0;

        loop {
            if !buf.has_remaining() {
                return Err(VarIntError::UnexpectedEof);
            }

            let byte = buf.get_u8();

            // Extract 7 bits and shift into position
            value |= ((byte & 0x7F) as i32) << (bytes_read * 7);
            bytes_read += 1;

            // Check for overflow
            if bytes_read > MAX_VARINT_SIZE {
                return Err(VarIntError::TooLarge);
            }

            // If continuation bit is not set, we're done
            if byte & 0x80 == 0 {
                break;
            }
        }

        Ok(VarInt(value))
    }

    /// Write a VarInt to a buffer.
    pub fn write_to<B: BufMut>(&self, buf: &mut B) {
        let mut value = self.0 as u32;

        loop {
            // Get 7 bits
            let mut byte = (value & 0x7F) as u8;
            value >>= 7;

            // Set continuation bit if more bytes follow
            if value != 0 {
                byte |= 0x80;
            }

            buf.put_u8(byte);

            if value == 0 {
                break;
            }
        }
    }

    /// Get the encoded size in bytes.
    pub fn encoded_size(&self) -> usize {
        let value = self.0 as u32;
        match value {
            0 => 1,
            v if v < 0x80 => 1,
            v if v < 0x4000 => 2,
            v if v < 0x200000 => 3,
            v if v < 0x10000000 => 4,
            _ => 5,
        }
    }
}

impl From<i32> for VarInt {
    fn from(value: i32) -> Self {
        VarInt(value)
    }
}

impl From<VarInt> for i32 {
    fn from(value: VarInt) -> Self {
        value.0
    }
}

/// Variable-length long (64-bit).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VarLong(pub i64);

impl VarLong {
    /// Create a new VarLong.
    pub fn new(value: i64) -> Self {
        Self(value)
    }

    /// Get the inner value.
    pub fn get(&self) -> i64 {
        self.0
    }

    /// Read a VarLong from a buffer.
    pub fn read_from<B: Buf>(buf: &mut B) -> Result<Self, VarIntError> {
        let mut value: i64 = 0;
        let mut bytes_read = 0;

        loop {
            if !buf.has_remaining() {
                return Err(VarIntError::UnexpectedEof);
            }

            let byte = buf.get_u8();

            value |= ((byte & 0x7F) as i64) << (bytes_read * 7);
            bytes_read += 1;

            if bytes_read > MAX_VARLONG_SIZE {
                return Err(VarIntError::TooLarge);
            }

            if byte & 0x80 == 0 {
                break;
            }
        }

        Ok(VarLong(value))
    }

    /// Write a VarLong to a buffer.
    pub fn write_to<B: BufMut>(&self, buf: &mut B) {
        let mut value = self.0 as u64;

        loop {
            let mut byte = (value & 0x7F) as u8;
            value >>= 7;

            if value != 0 {
                byte |= 0x80;
            }

            buf.put_u8(byte);

            if value == 0 {
                break;
            }
        }
    }
}

impl From<i64> for VarLong {
    fn from(value: i64) -> Self {
        VarLong(value)
    }
}

impl From<VarLong> for i64 {
    fn from(value: VarLong) -> Self {
        value.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::BytesMut;

    #[test]
    fn test_varint_roundtrip() {
        let values = [
            0, 1, 127, 128, 255, 256, 16383, 16384, 2097151, 2097152, -1, -100,
        ];

        for &value in &values {
            let varint = VarInt(value);
            let mut buf = BytesMut::new();
            varint.write_to(&mut buf);

            let decoded = VarInt::read_from(&mut buf).unwrap();
            assert_eq!(varint, decoded, "Failed for value: {}", value);
        }
    }

    #[test]
    fn test_varint_sizes() {
        assert_eq!(VarInt(0).encoded_size(), 1);
        assert_eq!(VarInt(1).encoded_size(), 1);
        assert_eq!(VarInt(127).encoded_size(), 1);
        assert_eq!(VarInt(128).encoded_size(), 2);
        assert_eq!(VarInt(16383).encoded_size(), 2);
        assert_eq!(VarInt(16384).encoded_size(), 3);
    }

    #[test]
    fn test_varlong_roundtrip() {
        let values = [0i64, 1, 127, 128, i64::MAX, i64::MIN, -1];

        for &value in &values {
            let varlong = VarLong(value);
            let mut buf = BytesMut::new();
            varlong.write_to(&mut buf);

            let decoded = VarLong::read_from(&mut buf).unwrap();
            assert_eq!(varlong, decoded);
        }
    }
}
