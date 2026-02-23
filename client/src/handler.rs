//! Packet handler trait and implementations.

use bytes::Bytes;
use soulsand_proto::state::{
    JoinGamePacket, LoginSuccessPacket, PingRequestPacket, StatusRequestPacket,
    StatusResponsePacket,
};
use soulsand_proto::ConnectionState;
use thiserror::Error;

/// Packet handler errors.
#[derive(Debug, Error)]
pub enum PacketHandlerError {
    #[error("Unknown packet ID: {0} in state {1:?}")]
    UnknownPacket(i32, ConnectionState),
    #[error("Invalid packet data: {0}")]
    InvalidData(String),
    #[error("State transition error: {0}")]
    StateError(String),
    #[error("Protocol error: {0}")]
    Protocol(String),
}

/// Result type for packet handlers.
pub type PacketHandlerResult<T = ()> = Result<T, PacketHandlerError>;

/// Packet handler trait for processing incoming packets.
pub trait PacketHandler: Send + Sync {
    /// Handle a status request packet.
    fn on_status_request(&mut self, packet: StatusRequestPacket) -> PacketHandlerResult {
        let _ = packet;
        Ok(())
    }

    /// Handle a status response packet.
    fn on_status_response(&mut self, packet: StatusResponsePacket) -> PacketHandlerResult {
        let _ = packet;
        Ok(())
    }

    /// Handle a ping request packet.
    fn on_ping_request(&mut self, packet: PingRequestPacket) -> PacketHandlerResult {
        let _ = packet;
        Ok(())
    }

    /// Handle a login success packet.
    fn on_login_success(&mut self, packet: LoginSuccessPacket) -> PacketHandlerResult {
        let _ = packet;
        Ok(())
    }

    /// Handle a join game packet.
    fn on_join_game(&mut self, packet: JoinGamePacket) -> PacketHandlerResult {
        let _ = packet;
        Ok(())
    }

    /// Handle an unknown packet.
    fn on_unknown_packet(
        &mut self,
        state: ConnectionState,
        id: i32,
        data: Bytes,
    ) -> PacketHandlerResult {
        let (_, _, _) = (state, id, data);
        Ok(())
    }
}

/// Default handler that logs all packets.
#[derive(Debug, Default)]
pub struct LoggingHandler;

impl PacketHandler for LoggingHandler {
    fn on_status_response(&mut self, packet: StatusResponsePacket) -> PacketHandlerResult {
        tracing::debug!("Status response: {}", packet.json_response);
        Ok(())
    }

    fn on_login_success(&mut self, packet: LoginSuccessPacket) -> PacketHandlerResult {
        tracing::info!("Login success: {} ({})", packet.username, packet.uuid);
        Ok(())
    }

    fn on_join_game(&mut self, packet: JoinGamePacket) -> PacketHandlerResult {
        tracing::info!(
            "Join game: entity_id={}, dimension={}, world={}",
            packet.entity_id,
            packet.dimension,
            packet.world_name
        );
        Ok(())
    }

    fn on_unknown_packet(
        &mut self,
        state: ConnectionState,
        id: i32,
        data: Bytes,
    ) -> PacketHandlerResult {
        tracing::debug!(
            "Unknown packet: state={:?}, id=0x{:02X}, len={}",
            state,
            id,
            data.len()
        );
        Ok(())
    }
}

/// Client-side packet handler for login sequence.
#[derive(Debug, Default)]
pub struct ClientLoginHandler {
    pub username: String,
    pub entity_id: Option<i32>,
    pub uuid: Option<uuid::Uuid>,
    pub logged_in: bool,
}

impl ClientLoginHandler {
    pub fn new(username: String) -> Self {
        Self {
            username,
            entity_id: None,
            uuid: None,
            logged_in: false,
        }
    }
}

impl PacketHandler for ClientLoginHandler {
    fn on_login_success(&mut self, packet: LoginSuccessPacket) -> PacketHandlerResult {
        tracing::info!("Login successful as {}", packet.username);
        self.uuid = Some(packet.uuid);
        Ok(())
    }

    fn on_join_game(&mut self, packet: JoinGamePacket) -> PacketHandlerResult {
        tracing::info!("Joined game with entity ID {}", packet.entity_id);
        self.entity_id = Some(packet.entity_id);
        self.logged_in = true;
        Ok(())
    }
}

/// Status handler for server ping.
#[derive(Debug, Default)]
pub struct StatusHandler {
    pub status_response: Option<String>,
}

impl PacketHandler for StatusHandler {
    fn on_status_response(&mut self, packet: StatusResponsePacket) -> PacketHandlerResult {
        self.status_response = Some(packet.json_response.clone());
        Ok(())
    }
}
