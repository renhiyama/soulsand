//! AI agent interface.

use thiserror::Error;

/// Agent errors.
#[derive(Debug, Error)]
pub enum AgentError {
    #[error("Action failed: {0}")]
    ActionFailed(String),
    #[error("Invalid state: {0}")]
    InvalidState(String),
    #[error("Perception error: {0}")]
    PerceptionError(String),
}

/// Agent configuration.
#[derive(Debug, Clone)]
pub struct AgentConfig {
    /// Agent name.
    pub name: String,
    /// Decision tick interval in milliseconds.
    pub tick_interval_ms: u64,
    /// Maximum actions per tick.
    pub max_actions_per_tick: usize,
    /// Enable debug logging.
    pub debug: bool,
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            name: "Agent".to_string(),
            tick_interval_ms: 50,
            max_actions_per_tick: 4,
            debug: false,
        }
    }
}

/// AI agent trait for implementing bot behavior.
///
/// This is the core trait that AI implementations should implement.
/// The agent receives world perceptions and produces actions.
pub trait Agent: Send + Sync {
    /// Initialize the agent.
    fn initialize(&mut self) -> Result<(), AgentError> {
        Ok(())
    }

    /// Process a perception update.
    fn on_perception(
        &mut self,
        perception: &crate::perception::Perception,
    ) -> Result<(), AgentError> {
        let _ = perception;
        Ok(())
    }

    /// Get the next action to perform.
    fn next_action(&mut self) -> Option<crate::action::Action> {
        None
    }

    /// Called when an action completes.
    fn on_action_complete(
        &mut self,
        action: &crate::action::Action,
        result: &crate::action::ActionResult,
    ) {
        let (_, _) = (action, result);
    }

    /// Shutdown the agent.
    fn shutdown(&mut self) -> Result<(), AgentError> {
        Ok(())
    }

    /// Get the agent's name.
    fn name(&self) -> &str {
        "Agent"
    }
}

/// A boxed agent for dynamic dispatch.
pub type BoxedAgent = Box<dyn Agent>;

/// Stub agent implementation for testing.
#[derive(Debug, Default)]
pub struct StubAgent {
    pub name: String,
    pub initialized: bool,
}

impl StubAgent {
    pub fn new(name: String) -> Self {
        Self {
            name,
            initialized: false,
        }
    }
}

impl Agent for StubAgent {
    fn initialize(&mut self) -> Result<(), AgentError> {
        self.initialized = true;
        Ok(())
    }

    fn name(&self) -> &str {
        &self.name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_agent_config_default() {
        let config = AgentConfig::default();
        assert_eq!(config.name, "Agent");
        assert_eq!(config.tick_interval_ms, 50);
        assert_eq!(config.max_actions_per_tick, 4);
        assert!(!config.debug);
    }

    #[test]
    fn test_stub_agent() {
        let mut agent = StubAgent::new("Test".to_string());
        assert!(!agent.initialized);

        agent.initialize().unwrap();
        assert!(agent.initialized);
        assert_eq!(agent.name(), "Test");
    }
}
