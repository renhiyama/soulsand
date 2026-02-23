//! TCP connection handling.

use soulsand_proto::packet::{Packet, PacketReader, PacketWriter};
use std::io;
use thiserror::Error;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::TcpStream;
use tokio::sync::mpsc;

/// Connection errors.
#[derive(Debug, Error)]
pub enum ConnectionError {
    #[error("IO error: {0}")]
    Io(#[from] io::Error),
    #[error("Connection closed")]
    Closed,
    #[error("Not connected")]
    NotConnected,
    #[error("Already connected")]
    AlreadyConnected,
    #[error("Packet error: {0}")]
    Packet(#[from] soulsand_proto::packet::PacketError),
    #[error("Timeout")]
    Timeout,
    #[error("Invalid state")]
    InvalidState,
}

/// A TCP connection with packet framing.
pub struct Connection {
    reader: Option<OwnedReadHalf>,
    writer: Option<OwnedWriteHalf>,
    packet_reader: PacketReader,
    packet_writer: PacketWriter,
    address: String,
    port: u16,
}

impl Connection {
    /// Create a new unconnected connection.
    pub fn new(address: String, port: u16) -> Self {
        Self {
            reader: None,
            writer: None,
            packet_reader: PacketReader::new(),
            packet_writer: PacketWriter::new(),
            address,
            port,
        }
    }

    /// Connect to the server.
    pub async fn connect(&mut self) -> Result<(), ConnectionError> {
        if self.writer.is_some() {
            return Err(ConnectionError::AlreadyConnected);
        }

        let addr = format!("{}:{}", self.address, self.port);
        let stream = TcpStream::connect(&addr).await?;
        let (read, write) = stream.into_split();

        self.reader = Some(read);
        self.writer = Some(write);

        Ok(())
    }

    /// Disconnect from the server.
    pub async fn disconnect(&mut self) {
        self.reader = None;
        self.writer = None;
        self.packet_reader = PacketReader::new();
        self.packet_writer = PacketWriter::new();
    }

    /// Check if connected.
    pub fn is_connected(&self) -> bool {
        self.writer.is_some() && self.reader.is_some()
    }

    /// Send a packet.
    pub async fn send(&mut self, packet: &Packet) -> Result<(), ConnectionError> {
        let writer = self.writer.as_mut().ok_or(ConnectionError::NotConnected)?;

        self.packet_writer.clear();
        self.packet_writer.write_packet(packet)?;
        let data = self.packet_writer.buffer();

        writer.write_all(data).await?;
        writer.flush().await?;

        Ok(())
    }

    /// Send a packet without length prefix (for handshake).
    pub async fn send_raw(&mut self, packet: &Packet) -> Result<(), ConnectionError> {
        let writer = self.writer.as_mut().ok_or(ConnectionError::NotConnected)?;

        self.packet_writer.clear();
        self.packet_writer.write_handshake(packet)?;
        let data = self.packet_writer.buffer();

        writer.write_all(data).await?;
        writer.flush().await?;

        Ok(())
    }

    /// Read the next packet.
    pub async fn recv(&mut self) -> Result<Packet, ConnectionError> {
        let reader = self.reader.as_mut().ok_or(ConnectionError::NotConnected)?;

        loop {
            // Try to read a packet from buffer
            if let Some(packet) = self.packet_reader.next_packet()? {
                return Ok(packet);
            }

            // Buffer is empty, read more data
            let mut buf = [0u8; 4096];
            let n = reader.read(&mut buf).await?;

            if n == 0 {
                return Err(ConnectionError::Closed);
            }

            self.packet_reader.feed(&buf[..n]);
        }
    }

    /// Try to read a packet without blocking.
    pub fn try_recv(&mut self) -> Result<Option<Packet>, ConnectionError> {
        Ok(self.packet_reader.next_packet()?)
    }

    /// Get the server address.
    pub fn address(&self) -> &str {
        &self.address
    }

    /// Get the server port.
    pub fn port(&self) -> u16 {
        self.port
    }
}

/// Split connection for concurrent read/write.
pub struct SplitConnection {
    pub tx: mpsc::Sender<Packet>,
    pub rx: mpsc::Receiver<Packet>,
}

impl SplitConnection {
    /// Split a connection into send/receive channels.
    pub fn split(conn: Connection) -> (SplitConnection, ConnectionReader, ConnectionWriter) {
        let (packet_tx, packet_rx) = mpsc::channel(100);
        let (send_tx, send_rx) = mpsc::channel(100);

        let split = SplitConnection {
            tx: send_tx.clone(),
            rx: packet_rx,
        };

        let reader = ConnectionReader {
            connection: conn,
            packet_tx,
            send_rx,
        };

        let writer = ConnectionWriter { tx: send_tx };

        (split, reader, writer)
    }
}

pub struct ConnectionReader {
    connection: Connection,
    packet_tx: mpsc::Sender<Packet>,
    send_rx: mpsc::Receiver<Packet>,
}

impl ConnectionReader {
    pub async fn run(mut self) -> Result<(), ConnectionError> {
        loop {
            tokio::select! {
                result = self.connection.recv() => {
                    match result {
                        Ok(packet) => {
                            if self.packet_tx.send(packet).await.is_err() {
                                break;
                            }
                        }
                        Err(ConnectionError::Closed) => break,
                        Err(e) => return Err(e),
                    }
                }
                packet = self.send_rx.recv() => {
                    if let Some(packet) = packet {
                        if let Err(e) = self.connection.send(&packet).await {
                            return Err(e);
                        }
                    } else {
                        break;
                    }
                }
            }
        }
        Ok(())
    }
}

pub struct ConnectionWriter {
    tx: mpsc::Sender<Packet>,
}

impl ConnectionWriter {
    pub async fn send(&self, packet: Packet) -> Result<(), ConnectionError> {
        self.tx
            .send(packet)
            .await
            .map_err(|_| ConnectionError::Closed)
    }
}
