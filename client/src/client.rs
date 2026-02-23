//! Minecraft client implementation.

use soulsand_proto::packet::Packet;
use soulsand_proto::state::{
    ConnectionState, HandshakePacket, JoinGamePacket, LoginStartPacket, LoginSuccessPacket,
    StatusRequestPacket, StatusResponsePacket,
};
use soulsand_world::World;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::connection::Connection;
use crate::handler::{PacketHandler, PacketHandlerError};

/// Client errors.
#[derive(Debug, Error)]
pub enum ClientError {
    #[error("Connection error: {0}")]
    Connection(#[from] crate::connection::ConnectionError),
    #[error("Packet handler error: {0}")]
    Handler(#[from] PacketHandlerError),
    #[error("Packet error: {0}")]
    Packet(#[from] soulsand_proto::PacketError),
    #[error("Not connected")]
    NotConnected,
    #[error("Already connected")]
    AlreadyConnected,
    #[error("Invalid state: {0}")]
    InvalidState(String),
    #[error("Login failed: {0}")]
    LoginFailed(String),
    #[error("Timeout")]
    Timeout,
}

/// Client configuration.
#[derive(Debug, Clone)]
pub struct ClientConfig {
    pub username: String,
    pub server_address: String,
    pub server_port: u16,
    pub protocol_version: i32,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            username: "Player".to_string(),
            server_address: "localhost".to_string(),
            server_port: 25565,
            protocol_version: 769, // 1.21.11
        }
    }
}

/// Client state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientState {
    Disconnected,
    Connecting,
    Handshake,
    Status,
    Login,
    Play,
    Error,
}

impl Default for ClientState {
    fn default() -> Self {
        Self::Disconnected
    }
}

/// Minecraft client.
pub struct Client<H: PacketHandler> {
    config: ClientConfig,
    connection: Connection,
    handler: Arc<Mutex<H>>,
    state: ClientState,
    world: Option<World>,
    entity_id: Option<i32>,
    uuid: Option<Uuid>,
}

impl<H: PacketHandler + 'static> Client<H> {
    /// Create a new client with the given configuration and handler.
    pub fn new(config: ClientConfig, handler: H) -> Self {
        let connection = Connection::new(config.server_address.clone(), config.server_port);

        Self {
            config,
            connection,
            handler: Arc::new(Mutex::new(handler)),
            state: ClientState::Disconnected,
            world: None,
            entity_id: None,
            uuid: None,
        }
    }

    /// Get the client configuration.
    pub fn config(&self) -> &ClientConfig {
        &self.config
    }

    /// Get the current client state.
    pub fn state(&self) -> ClientState {
        self.state
    }

    /// Get the world reference.
    pub fn world(&self) -> Option<&World> {
        self.world.as_ref()
    }

    /// Get the entity ID.
    pub fn entity_id(&self) -> Option<i32> {
        self.entity_id
    }

    /// Get the player UUID.
    pub fn uuid(&self) -> Option<Uuid> {
        self.uuid
    }

    /// Check if connected and in play state.
    pub fn is_in_game(&self) -> bool {
        self.state == ClientState::Play
    }

    /// Check if connected.
    pub fn is_connected(&self) -> bool {
        self.connection.is_connected()
    }

    /// Connect to the server and complete the login sequence.
    pub async fn connect(&mut self) -> Result<(), ClientError> {
        if self.is_connected() {
            return Err(ClientError::AlreadyConnected);
        }

        self.state = ClientState::Connecting;

        // Establish TCP connection
        self.connection.connect().await?;
        self.state = ClientState::Handshake;

        // Send handshake
        self.send_handshake().await?;

        // Transition to login state
        self.state = ClientState::Login;

        // Send login start
        self.send_login_start().await?;

        // Wait for login success and process packets until we reach play state
        self.process_login_sequence().await?;

        Ok(())
    }

    /// Disconnect from the server.
    pub async fn disconnect(&mut self) {
        self.connection.disconnect().await;
        self.state = ClientState::Disconnected;
        self.world = None;
    }

    /// Send a handshake packet.
    async fn send_handshake(&mut self) -> Result<(), ClientError> {
        let handshake = HandshakePacket {
            protocol_version: self.config.protocol_version,
            server_address: self.config.server_address.clone(),
            server_port: self.config.server_port,
            next_state: 2, // Login
        };

        let packet = Packet::new(HandshakePacket::ID, handshake.encode());
        self.connection.send_raw(&packet).await?;

        Ok(())
    }

    /// Send login start packet.
    async fn send_login_start(&mut self) -> Result<(), ClientError> {
        let login_start = LoginStartPacket {
            name: self.config.username.clone(),
            player_uuid: None,
        };

        let packet = Packet::new(LoginStartPacket::ID, login_start.encode());
        self.connection.send(&packet).await?;

        Ok(())
    }

    /// Process the login sequence until we reach play state.
    async fn process_login_sequence(&mut self) -> Result<(), ClientError> {
        loop {
            let packet = self.connection.recv().await?;

            // Process packet - we need to handle state transitions carefully
            // to avoid borrow checker issues
            let packet_id = packet.id;
            let packet_data = packet.data;

            match self.state {
                ClientState::Login => {
                    match packet_id {
                        LoginSuccessPacket::ID => {
                            let login_success =
                                LoginSuccessPacket::decode(&mut packet_data.clone())?;
                            {
                                let mut handler = self.handler.lock().await;
                                handler.on_login_success(login_success.clone())?;
                            }
                            self.uuid = Some(login_success.uuid);
                        }
                        JoinGamePacket::ID => {
                            let join_game = JoinGamePacket::decode(&mut packet_data.clone())?;
                            {
                                let mut handler = self.handler.lock().await;
                                handler.on_join_game(join_game.clone())?;
                            }

                            self.entity_id = Some(join_game.entity_id);
                            self.state = ClientState::Play;

                            // Create the world
                            use soulsand_registry::RegistryLoader;
                            let manifest = RegistryLoader::create_default_manifest();
                            let registry = RegistryLoader::load_blocks(&manifest);
                            self.world = Some(World::new(
                                registry,
                                join_game.world_name,
                                join_game.hashed_seed,
                            ));
                        }
                        _ => {
                            let mut handler = self.handler.lock().await;
                            handler.on_unknown_packet(
                                ConnectionState::Login,
                                packet_id,
                                packet_data,
                            )?;
                        }
                    }
                }
                ClientState::Play => {
                    let mut handler = self.handler.lock().await;
                    handler.on_unknown_packet(ConnectionState::Play, packet_id, packet_data)?;
                }
                _ => {
                    let mut handler = self.handler.lock().await;
                    handler.on_unknown_packet(
                        ConnectionState::Handshake,
                        packet_id,
                        packet_data,
                    )?;
                }
            }

            if self.state == ClientState::Play || self.state == ClientState::Error {
                break;
            }
        }

        if self.state == ClientState::Error {
            return Err(ClientError::LoginFailed(
                "Login sequence failed".to_string(),
            ));
        }

        Ok(())
    }

    /// Run the client main loop.
    pub async fn run(&mut self) -> Result<(), ClientError> {
        if !self.is_connected() {
            self.connect().await?;
        }

        loop {
            let packet = self.connection.recv().await?;
            let packet_id = packet.id;
            let packet_data = packet.data;

            let conn_state = match self.state {
                ClientState::Play => ConnectionState::Play,
                ClientState::Login => ConnectionState::Login,
                ClientState::Status => ConnectionState::Status,
                _ => ConnectionState::Handshake,
            };

            let mut handler = self.handler.lock().await;
            handler.on_unknown_packet(conn_state, packet_id, packet_data)?;
            drop(handler);

            if self.state == ClientState::Error {
                break;
            }
        }

        Ok(())
    }

    /// Ping the server without logging in.
    pub async fn ping(&mut self) -> Result<String, ClientError> {
        // This is a simplified ping implementation
        // For a full implementation, we'd need to handle the status state machine

        let status_request = StatusRequestPacket;
        let packet = Packet::new(StatusRequestPacket::ID, status_request.encode());

        // Send handshake for status
        let handshake = HandshakePacket {
            protocol_version: self.config.protocol_version,
            server_address: self.config.server_address.clone(),
            server_port: self.config.server_port,
            next_state: 1, // Status
        };

        let hs_packet = Packet::new(HandshakePacket::ID, handshake.encode());
        self.connection.send_raw(&hs_packet).await?;
        self.connection.send(&packet).await?;

        let response_packet = self.connection.recv().await?;
        let response = StatusResponsePacket::decode(&mut response_packet.data.clone())?;

        Ok(response.json_response)
    }
}

/// Create a client with the default logging handler.
pub fn create_client(config: ClientConfig) -> Client<crate::handler::LoggingHandler> {
    Client::new(config, crate::handler::LoggingHandler)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handler::LoggingHandler;

    #[test]
    fn test_client_config_default() {
        let config = ClientConfig::default();
        assert_eq!(config.username, "Player");
        assert_eq!(config.server_address, "localhost");
        assert_eq!(config.server_port, 25565);
        assert_eq!(config.protocol_version, 769);
    }

    #[test]
    fn test_client_state_default() {
        assert_eq!(ClientState::default(), ClientState::Disconnected);
    }

    #[test]
    fn test_client_creation() {
        let config = ClientConfig::default();
        let client: Client<LoggingHandler> = Client::new(config, LoggingHandler);

        assert_eq!(client.state(), ClientState::Disconnected);
        assert!(!client.is_connected());
        assert!(!client.is_in_game());
    }
}
