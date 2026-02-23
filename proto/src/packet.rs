//! Packet framing and I/O for Minecraft protocol.

use bytes::{Buf, BufMut, Bytes, BytesMut};
use std::io::Cursor;
use thiserror::Error;

use crate::varint::{VarInt, VarIntError};

/// Errors that can occur during packet operations.
#[derive(Debug, Error)]
pub enum PacketError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("VarInt error: {0}")]
    VarInt(#[from] VarIntError),
    #[error("Packet too large: {0} bytes")]
    PacketTooLarge(usize),
    #[error("Invalid packet ID: {0}")]
    InvalidPacketId(i32),
    #[error("Unexpected end of packet data")]
    UnexpectedEof,
    #[error("Packet decode error: {0}")]
    DecodeError(String),
}

/// Maximum packet size (2 MiB)
const MAX_PACKET_SIZE: usize = 2 * 1024 * 1024;

/// A packet with an ID and payload.
#[derive(Debug, Clone)]
pub struct Packet {
    pub id: i32,
    pub data: Bytes,
}

impl Packet {
    pub fn new(id: i32, data: Bytes) -> Self {
        Self { id, data }
    }

    pub fn empty(id: i32) -> Self {
        Self {
            id,
            data: Bytes::new(),
        }
    }
}

/// Read packets from a byte stream.
///
/// Minecraft packet format:
/// - Packet Length (VarInt)
/// - Packet ID (VarInt)
/// - Packet Data (remaining bytes)
pub struct PacketReader {
    buffer: BytesMut,
}

impl PacketReader {
    pub fn new() -> Self {
        Self {
            buffer: BytesMut::new(),
        }
    }

    /// Add data to the buffer.
    pub fn feed(&mut self, data: &[u8]) {
        self.buffer.extend_from_slice(data);
    }

    /// Try to read the next packet.
    ///
    /// Returns `Ok(None)` if there isn't enough data for a complete packet.
    pub fn next_packet(&mut self) -> Result<Option<Packet>, PacketError> {
        let mut cursor = Cursor::new(&self.buffer[..]);

        // Try to read packet length
        let length = match VarInt::read_from(&mut cursor) {
            Ok(v) => v.get(),
            Err(VarIntError::UnexpectedEof) => return Ok(None),
            Err(e) => return Err(e.into()),
        };

        // Validate packet size
        if length < 0 || length as usize > MAX_PACKET_SIZE {
            return Err(PacketError::PacketTooLarge(length as usize));
        }

        let length_usize = length as usize;
        let packet_start = cursor.position() as usize;
        let packet_end = packet_start + length_usize;

        // Check if we have enough data
        if self.buffer.len() < packet_end {
            return Ok(None);
        }

        // Read packet ID
        let mut id_cursor = Cursor::new(&self.buffer[packet_start..packet_end]);
        let packet_id = VarInt::read_from(&mut id_cursor)?.get();

        // Extract packet data
        let data_start = id_cursor.position() as usize;
        let packet_data = self.buffer[packet_start + data_start..packet_end].to_vec();

        // Remove consumed bytes from buffer
        self.buffer.advance(packet_end);

        Ok(Some(Packet {
            id: packet_id,
            data: Bytes::from(packet_data),
        }))
    }

    /// Get the current buffer length.
    pub fn buffer_len(&self) -> usize {
        self.buffer.len()
    }
}

impl Default for PacketReader {
    fn default() -> Self {
        Self::new()
    }
}

/// Write packets to a byte buffer.
pub struct PacketWriter {
    buffer: BytesMut,
}

impl PacketWriter {
    pub fn new() -> Self {
        Self {
            buffer: BytesMut::new(),
        }
    }

    /// Write a packet to the buffer.
    pub fn write_packet(&mut self, packet: &Packet) -> Result<(), PacketError> {
        // Calculate total length (packet ID + data)
        let id_varint = VarInt::from(packet.id);
        let total_length = id_varint.encoded_size() + packet.data.len();

        // Write packet length
        VarInt::from(total_length as i32).write_to(&mut self.buffer);

        // Write packet ID
        id_varint.write_to(&mut self.buffer);

        // Write packet data
        self.buffer.extend_from_slice(&packet.data);

        Ok(())
    }

    /// Write a handshake packet (special format without length prefix for initial handshake).
    pub fn write_handshake(&mut self, packet: &Packet) -> Result<(), PacketError> {
        // Write packet ID
        VarInt::from(packet.id).write_to(&mut self.buffer);

        // Write packet data
        self.buffer.extend_from_slice(&packet.data);

        Ok(())
    }

    /// Get the written bytes.
    pub fn into_bytes(self) -> BytesMut {
        self.buffer
    }

    /// Get a reference to the buffer.
    pub fn buffer(&self) -> &[u8] {
        &self.buffer
    }

    /// Clear the buffer.
    pub fn clear(&mut self) {
        self.buffer.clear();
    }
}

impl Default for PacketWriter {
    fn default() -> Self {
        Self::new()
    }
}

/// Helper trait for reading/writing Minecraft data types.
pub trait MinecraftBuf: Buf + Sized {
    fn read_i8(&mut self) -> Result<i8, PacketError> {
        Ok(self.get_i8())
    }

    fn read_i16(&mut self) -> Result<i16, PacketError> {
        Ok(self.get_i16())
    }

    fn read_i32(&mut self) -> Result<i32, PacketError> {
        Ok(self.get_i32())
    }

    fn read_i64(&mut self) -> Result<i64, PacketError> {
        Ok(self.get_i64())
    }

    fn read_u8(&mut self) -> Result<u8, PacketError> {
        Ok(self.get_u8())
    }

    fn read_u16(&mut self) -> Result<u16, PacketError> {
        Ok(self.get_u16())
    }

    fn read_u32(&mut self) -> Result<u32, PacketError> {
        Ok(self.get_u32())
    }

    fn read_u64(&mut self) -> Result<u64, PacketError> {
        Ok(self.get_u64())
    }

    fn read_f32(&mut self) -> Result<f32, PacketError> {
        Ok(self.get_f32())
    }

    fn read_f64(&mut self) -> Result<f64, PacketError> {
        Ok(self.get_f64())
    }

    fn read_bool(&mut self) -> Result<bool, PacketError> {
        Ok(self.get_u8() != 0)
    }

    fn read_varint(&mut self) -> Result<VarInt, PacketError> {
        Ok(VarInt::read_from(self)?)
    }

    fn read_string(&mut self, max_len: usize) -> Result<String, PacketError> {
        let len = self.read_varint()?.get() as usize;
        if len > max_len {
            return Err(PacketError::DecodeError(format!(
                "String too long: {} > {}",
                len, max_len
            )));
        }
        if self.remaining() < len {
            return Err(PacketError::UnexpectedEof);
        }
        let bytes = self.copy_to_bytes(len);
        String::from_utf8(bytes.to_vec())
            .map_err(|_| PacketError::DecodeError("Invalid UTF-8 string".to_string()))
    }

    fn read_uuid(&mut self) -> Result<uuid::Uuid, PacketError> {
        if self.remaining() < 16 {
            return Err(PacketError::UnexpectedEof);
        }
        let mut bytes = [0u8; 16];
        self.copy_to_slice(&mut bytes);
        Ok(uuid::Uuid::from_bytes(bytes))
    }
}

impl<T: Buf> MinecraftBuf for T {}

/// Helper trait for writing Minecraft data types.
pub trait MinecraftBufMut: BufMut + Sized {
    fn write_i8(&mut self, value: i8) {
        self.put_i8(value);
    }

    fn write_i16(&mut self, value: i16) {
        self.put_i16(value);
    }

    fn write_i32(&mut self, value: i32) {
        self.put_i32(value);
    }

    fn write_i64(&mut self, value: i64) {
        self.put_i64(value);
    }

    fn write_u8(&mut self, value: u8) {
        self.put_u8(value);
    }

    fn write_u16(&mut self, value: u16) {
        self.put_u16(value);
    }

    fn write_u32(&mut self, value: u32) {
        self.put_u32(value);
    }

    fn write_u64(&mut self, value: u64) {
        self.put_u64(value);
    }

    fn write_f32(&mut self, value: f32) {
        self.put_f32(value);
    }

    fn write_f64(&mut self, value: f64) {
        self.put_f64(value);
    }

    fn write_bool(&mut self, value: bool) {
        self.put_u8(if value { 1 } else { 0 });
    }

    fn write_varint(&mut self, value: VarInt) {
        value.write_to(self);
    }

    fn write_string(&mut self, value: &str) {
        let bytes = value.as_bytes();
        self.write_varint(VarInt::from(bytes.len() as i32));
        self.put_slice(bytes);
    }

    fn write_uuid(&mut self, uuid: uuid::Uuid) {
        self.put_slice(&uuid.as_bytes()[..]);
    }
}

impl<T: BufMut> MinecraftBufMut for T {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_packet_reader_writer() {
        let mut writer = PacketWriter::new();

        let packet = Packet::new(0x02, Bytes::from(vec![0x01, 0x02, 0x03]));
        writer.write_packet(&packet).unwrap();

        let mut reader = PacketReader::new();
        reader.feed(&writer.into_bytes()[..]);

        let read_packet = reader.next_packet().unwrap().unwrap();
        assert_eq!(read_packet.id, 0x02);
        assert_eq!(read_packet.data.as_ref(), &[0x01, 0x02, 0x03]);
    }

    #[test]
    fn test_string_roundtrip() {
        use bytes::BytesMut;

        let mut buf = BytesMut::new();
        buf.write_string("Hello, World!");

        let mut cursor = Cursor::new(&buf[..]);
        let string = cursor.read_string(100).unwrap();
        assert_eq!(string, "Hello, World!");
    }
}
