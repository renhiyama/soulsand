//! AI API for Minecraft client.
//!
//! This crate provides the API surface for AI-driven client behavior.
//! Currently a stub - ML integration to be added.

mod action;
mod agent;
mod perception;

pub use action::{Action, ActionQueue, ActionResult};
pub use agent::{Agent, AgentConfig, AgentError};
pub use perception::{BlockPerception, Perception, WorldPerception};
