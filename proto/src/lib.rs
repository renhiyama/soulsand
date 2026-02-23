//! Protocol versioning and packet framing for Minecraft protocol.
//!
//! This crate provides the core protocol abstractions for Minecraft network communication.

pub mod packet;
pub mod state;
mod varint;
mod version;

pub use packet::{Packet, PacketError, PacketReader, PacketWriter};
pub use state::ConnectionState;
pub use varint::{VarInt, VarIntError};
pub use version::{ProtocolVersion, VersionError};

/// Minecraft 1.21.11 protocol version
pub const PROTOCOL_1_21_11: i32 = 769;
