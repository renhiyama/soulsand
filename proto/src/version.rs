//! Protocol version trait and implementations.

use thiserror::Error;

/// Errors that can occur when working with protocol versions.
#[derive(Debug, Error)]
pub enum VersionError {
    #[error("Unknown protocol version: {0}")]
    UnknownVersion(i32),
    #[error("Unsupported protocol version: {0}")]
    UnsupportedVersion(i32),
    #[error("Version mismatch: expected {expected}, got {actual}")]
    VersionMismatch { expected: i32, actual: i32 },
}

/// Trait for protocol version information.
///
/// This trait allows for extensible protocol version support without
/// hardcoding specific versions. Implementations can be added for
/// different Minecraft versions dynamically.
pub trait ProtocolVersion: Send + Sync + std::fmt::Debug {
    /// Returns the protocol number for this version.
    fn protocol_id(&self) -> i32;

    /// Returns the version string (e.g., "1.21.11").
    fn version_string(&self) -> &'static str;

    /// Returns the data version for this protocol.
    fn data_version(&self) -> i32;

    /// Check if this version supports features.
    fn supports_feature(&self, feature: ProtocolFeature) -> bool;
}

/// Protocol features that may vary between versions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtocolFeature {
    /// Chunk sections use block states directly
    DirectBlockStates,
    /// Network compression is available
    Compression,
    /// Chat signing is required
    ChatSigning,
    /// Cookie support
    Cookies,
}

/// Implementation for Minecraft 1.21.11
#[derive(Debug, Clone, Copy, Default)]
pub struct Version1_21_11;

impl ProtocolVersion for Version1_21_11 {
    fn protocol_id(&self) -> i32 {
        769
    }

    fn version_string(&self) -> &'static str {
        "1.21.11"
    }

    fn data_version(&self) -> i32 {
        4189
    }

    fn supports_feature(&self, feature: ProtocolFeature) -> bool {
        match feature {
            ProtocolFeature::DirectBlockStates => true,
            ProtocolFeature::Compression => true,
            ProtocolFeature::ChatSigning => true,
            ProtocolFeature::Cookies => true,
        }
    }
}

/// Get the default protocol version (1.21.11).
pub fn default_version() -> impl ProtocolVersion {
    Version1_21_11
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version_1_21_11() {
        let version = Version1_21_11;
        assert_eq!(version.protocol_id(), 769);
        assert_eq!(version.version_string(), "1.21.11");
        assert_eq!(version.data_version(), 4189);
        assert!(version.supports_feature(ProtocolFeature::Compression));
    }
}
