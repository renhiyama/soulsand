//! Connection state machine for Minecraft protocol.

use crate::packet::{MinecraftBuf, MinecraftBufMut};
use crate::varint::VarInt;
use bytes::{Buf, Bytes, BytesMut};

/// Minecraft connection states.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConnectionState {
    /// Initial state after TCP connection.
    #[default]
    Handshake,
    /// Status requests (ping).
    Status,
    /// Login/authentication.
    Login,
    /// Main game state.
    Play,
    /// Transfer to another server.
    Transfer,
}

impl ConnectionState {
    /// Check if a packet is valid in this state.
    pub fn can_receive(&self, packet_id: i32, direction: PacketDirection) -> bool {
        match (self, direction) {
            (ConnectionState::Handshake, PacketDirection::Serverbound) => packet_id == 0x00,
            (ConnectionState::Handshake, PacketDirection::Clientbound) => false,
            (ConnectionState::Status, PacketDirection::Serverbound) => {
                matches!(packet_id, 0x00 | 0x01)
            }
            (ConnectionState::Status, PacketDirection::Clientbound) => {
                matches!(packet_id, 0x00 | 0x01)
            }
            (ConnectionState::Login, PacketDirection::Serverbound) => {
                matches!(packet_id, 0x00 | 0x01 | 0x02 | 0x03)
            }
            (ConnectionState::Login, PacketDirection::Clientbound) => {
                matches!(packet_id, 0x00 | 0x01 | 0x02 | 0x03 | 0x04)
            }
            (ConnectionState::Play, _) => true,
            (ConnectionState::Transfer, _) => false,
        }
    }
}

/// Packet direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketDirection {
    Serverbound,
    Clientbound,
}

/// Handshake packet (serverbound, handshake state).
#[derive(Debug, Clone)]
pub struct HandshakePacket {
    pub protocol_version: i32,
    pub server_address: String,
    pub server_port: u16,
    pub next_state: i32,
}

impl HandshakePacket {
    pub const ID: i32 = 0x00;

    pub fn decode(data: &mut Bytes) -> Result<Self, crate::packet::PacketError> {
        let mut cursor = std::io::Cursor::new(data.as_ref());

        let protocol_version = cursor.read_varint()?.get();
        let server_address = cursor.read_string(255)?;
        let server_port = cursor.read_u16()?;
        let next_state = cursor.read_varint()?.get();

        Ok(Self {
            protocol_version,
            server_address,
            server_port,
            next_state,
        })
    }

    pub fn encode(&self) -> Bytes {
        let mut buf = BytesMut::new();

        buf.write_varint(VarInt::from(self.protocol_version));
        buf.write_string(&self.server_address);
        buf.write_u16(self.server_port);
        buf.write_varint(VarInt::from(self.next_state));

        buf.freeze()
    }
}

/// Status request packet (serverbound, status state).
#[derive(Debug, Clone)]
pub struct StatusRequestPacket;

impl StatusRequestPacket {
    pub const ID: i32 = 0x00;

    pub fn decode(_data: &mut Bytes) -> Result<Self, crate::packet::PacketError> {
        Ok(Self)
    }

    pub fn encode(&self) -> Bytes {
        Bytes::new()
    }
}

/// Status response packet (clientbound, status state).
#[derive(Debug, Clone)]
pub struct StatusResponsePacket {
    pub json_response: String,
}

impl StatusResponsePacket {
    pub const ID: i32 = 0x00;

    pub fn decode(data: &mut Bytes) -> Result<Self, crate::packet::PacketError> {
        let mut cursor = std::io::Cursor::new(data.as_ref());
        let json_response = cursor.read_string(32767)?;
        Ok(Self { json_response })
    }

    pub fn encode(&self) -> Bytes {
        let mut buf = BytesMut::new();
        buf.write_string(&self.json_response);
        buf.freeze()
    }
}

/// Ping request packet (serverbound, status state).
#[derive(Debug, Clone)]
pub struct PingRequestPacket {
    pub payload: i64,
}

impl PingRequestPacket {
    pub const ID: i32 = 0x01;

    pub fn decode(data: &mut Bytes) -> Result<Self, crate::packet::PacketError> {
        let mut cursor = std::io::Cursor::new(data.as_ref());
        let payload = cursor.read_i64()?;
        Ok(Self { payload })
    }

    pub fn encode(&self) -> Bytes {
        let mut buf = BytesMut::new();
        buf.write_i64(self.payload);
        buf.freeze()
    }
}

/// Login start packet (serverbound, login state).
#[derive(Debug, Clone)]
pub struct LoginStartPacket {
    pub name: String,
    pub player_uuid: Option<uuid::Uuid>,
}

impl LoginStartPacket {
    pub const ID: i32 = 0x00;

    pub fn decode(data: &mut Bytes) -> Result<Self, crate::packet::PacketError> {
        let mut cursor = std::io::Cursor::new(data.as_ref());
        let name = cursor.read_string(16)?;
        let player_uuid = if cursor.remaining() >= 16 {
            Some(cursor.read_uuid()?)
        } else {
            None
        };
        Ok(Self { name, player_uuid })
    }

    pub fn encode(&self) -> Bytes {
        let mut buf = BytesMut::new();
        buf.write_string(&self.name);
        if let Some(uuid) = self.player_uuid {
            buf.write_uuid(uuid);
        }
        buf.freeze()
    }
}

/// Login success packet (clientbound, login state).
#[derive(Debug, Clone)]
pub struct LoginSuccessPacket {
    pub uuid: uuid::Uuid,
    pub username: String,
    pub properties: Vec<Property>,
}

#[derive(Debug, Clone)]
pub struct Property {
    pub name: String,
    pub value: String,
    pub signature: Option<String>,
}

impl LoginSuccessPacket {
    pub const ID: i32 = 0x02;

    pub fn decode(data: &mut Bytes) -> Result<Self, crate::packet::PacketError> {
        let mut cursor = std::io::Cursor::new(data.as_ref());
        let uuid = cursor.read_uuid()?;
        let username = cursor.read_string(16)?;

        let num_properties = cursor.read_varint()?.get() as usize;
        let mut properties = Vec::with_capacity(num_properties);

        for _ in 0..num_properties {
            let name = cursor.read_string(32767)?;
            let value = cursor.read_string(32767)?;
            let has_signature = cursor.read_bool()?;
            let signature = if has_signature {
                Some(cursor.read_string(32767)?)
            } else {
                None
            };
            properties.push(Property {
                name,
                value,
                signature,
            });
        }

        Ok(Self {
            uuid,
            username,
            properties,
        })
    }
}

/// Game join packet (clientbound, play state).
#[derive(Debug, Clone)]
pub struct JoinGamePacket {
    pub entity_id: i32,
    pub is_hardcore: bool,
    pub game_mode: i8,
    pub previous_game_mode: i8,
    pub dimension_names: Vec<String>,
    pub dimension_codec: Bytes,
    pub dimension: String,
    pub world_name: String,
    pub hashed_seed: i64,
    pub max_players: VarInt,
    pub view_distance: VarInt,
    pub simulation_distance: VarInt,
    pub reduced_debug_info: bool,
    pub enable_respawn_screen: bool,
    pub is_debug: bool,
    pub is_flat: bool,
    pub death_location: Option<(String, i32, i32, i32)>,
    pub portal_cooldown: VarInt,
    pub sea_level_height: VarInt,
    pub enforce_secure_chat: bool,
}

impl JoinGamePacket {
    pub const ID: i32 = 0x27;

    pub fn decode(data: &mut Bytes) -> Result<Self, crate::packet::PacketError> {
        let mut cursor = std::io::Cursor::new(data.as_ref());

        let entity_id = cursor.read_i32()?;
        let is_hardcore = cursor.read_bool()?;
        let game_mode = cursor.read_i8()?;
        let previous_game_mode = cursor.read_i8()?;

        let num_dimensions = cursor.read_varint()?.get() as usize;
        let mut dimension_names = Vec::with_capacity(num_dimensions);
        for _ in 0..num_dimensions {
            dimension_names.push(cursor.read_string(32767)?);
        }

        // Read dimension codec (nbt data - simplified as raw bytes for now)
        let codec_len = cursor.read_varint()?.get() as usize;
        if cursor.remaining() < codec_len {
            return Err(crate::packet::PacketError::UnexpectedEof);
        }
        let dimension_codec = cursor.copy_to_bytes(codec_len);

        let dimension = cursor.read_string(32767)?;
        let world_name = cursor.read_string(32767)?;
        let hashed_seed = cursor.read_i64()?;
        let max_players = cursor.read_varint()?;
        let view_distance = cursor.read_varint()?;
        let simulation_distance = cursor.read_varint()?;
        let reduced_debug_info = cursor.read_bool()?;
        let enable_respawn_screen = cursor.read_bool()?;
        let is_debug = cursor.read_bool()?;
        let is_flat = cursor.read_bool()?;

        let has_death_location = cursor.read_bool()?;
        let death_location = if has_death_location {
            let dimension = cursor.read_string(32767)?;
            let pos = (cursor.read_i32()?, cursor.read_i32()?, cursor.read_i32()?);
            Some((dimension, pos.0, pos.1, pos.2))
        } else {
            None
        };

        let portal_cooldown = cursor.read_varint()?;
        let sea_level_height = cursor.read_varint()?;
        let enforce_secure_chat = cursor.read_bool()?;

        Ok(Self {
            entity_id,
            is_hardcore,
            game_mode,
            previous_game_mode,
            dimension_names,
            dimension_codec,
            dimension,
            world_name,
            hashed_seed,
            max_players,
            view_distance,
            simulation_distance,
            reduced_debug_info,
            enable_respawn_screen,
            is_debug,
            is_flat,
            death_location,
            portal_cooldown,
            sea_level_height,
            enforce_secure_chat,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_handshake_packet() {
        let handshake = HandshakePacket {
            protocol_version: 769,
            server_address: "localhost".to_string(),
            server_port: 25565,
            next_state: 2,
        };

        let encoded = handshake.encode();
        let mut data = encoded.clone();
        let decoded = HandshakePacket::decode(&mut data).unwrap();

        assert_eq!(decoded.protocol_version, 769);
        assert_eq!(decoded.server_address, "localhost");
        assert_eq!(decoded.server_port, 25565);
        assert_eq!(decoded.next_state, 2);
    }

    #[test]
    fn test_ping_packet() {
        let ping = PingRequestPacket { payload: 12345 };
        let encoded = ping.encode();
        let mut data = encoded.clone();
        let decoded = PingRequestPacket::decode(&mut data).unwrap();
        assert_eq!(decoded.payload, 12345);
    }
}
