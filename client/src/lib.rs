//! Minecraft client implementation.
//!
//! Provides TCP connection, protocol state machine, and packet handling.

mod client;
mod connection;
mod handler;

pub use client::{Client, ClientConfig, ClientError, ClientState};
pub use connection::{Connection, ConnectionError};
pub use handler::{PacketHandler, PacketHandlerResult};
