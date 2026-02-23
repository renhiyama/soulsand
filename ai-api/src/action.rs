//! Action system for AI agents.

use soulsand_world::BlockPos;
use std::collections::VecDeque;

/// Action result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionResult {
    Success,
    Partial,
    Failed(String),
    Cancelled,
}

impl ActionResult {
    pub fn is_success(&self) -> bool {
        matches!(self, ActionResult::Success)
    }

    pub fn is_failed(&self) -> bool {
        matches!(self, ActionResult::Failed(_))
    }
}

/// An action that an AI agent can perform.
#[derive(Debug, Clone)]
pub enum Action {
    /// Move to a position.
    MoveTo {
        target: BlockPos,
        allow_flight: bool,
    },
    /// Look at a position.
    LookAt { target: BlockPos },
    /// Break a block at a position.
    BreakBlock { pos: BlockPos },
    /// Place a block.
    PlaceBlock {
        pos: BlockPos,
        block_name: String,
        block_state_id: u32,
    },
    /// Use an item.
    UseItem { slot: u8 },
    /// Use item on a block.
    UseItemOnBlock {
        slot: u8,
        block_pos: BlockPos,
        face: BlockFace,
    },
    /// Drop an item.
    DropItem { slot: u8, drop_all: bool },
    /// Swap inventory slots.
    SwapSlots { from: u8, to: u8 },
    /// Chat message.
    Chat { message: String },
    /// Wait for a duration.
    Wait { duration_ms: u64 },
    /// Custom action.
    Custom {
        name: String,
        data: serde_json::Value,
    },
}

impl Action {
    /// Create a move action.
    pub fn move_to(pos: BlockPos) -> Self {
        Self::MoveTo {
            target: pos,
            allow_flight: false,
        }
    }

    /// Create a break block action.
    pub fn break_block(pos: BlockPos) -> Self {
        Self::BreakBlock { pos }
    }

    /// Create a place block action.
    pub fn place_block(pos: BlockPos, block_name: String, block_state_id: u32) -> Self {
        Self::PlaceBlock {
            pos,
            block_name,
            block_state_id,
        }
    }

    /// Create a chat action.
    pub fn chat(message: String) -> Self {
        Self::Chat { message }
    }

    /// Get the action name.
    pub fn name(&self) -> &'static str {
        match self {
            Action::MoveTo { .. } => "MoveTo",
            Action::LookAt { .. } => "LookAt",
            Action::BreakBlock { .. } => "BreakBlock",
            Action::PlaceBlock { .. } => "PlaceBlock",
            Action::UseItem { .. } => "UseItem",
            Action::UseItemOnBlock { .. } => "UseItemOnBlock",
            Action::DropItem { .. } => "DropItem",
            Action::SwapSlots { .. } => "SwapSlots",
            Action::Chat { .. } => "Chat",
            Action::Wait { .. } => "Wait",
            Action::Custom { .. } => "Custom",
        }
    }
}

/// Block face for interactions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockFace {
    Bottom = 0,
    Top = 1,
    North = 2,
    South = 3,
    West = 4,
    East = 5,
}

impl BlockFace {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Bottom),
            1 => Some(Self::Top),
            2 => Some(Self::North),
            3 => Some(Self::South),
            4 => Some(Self::West),
            5 => Some(Self::East),
            _ => None,
        }
    }

    pub fn to_u8(self) -> u8 {
        self as u8
    }

    /// Get the opposite face.
    pub fn opposite(self) -> Self {
        match self {
            BlockFace::Bottom => BlockFace::Top,
            BlockFace::Top => BlockFace::Bottom,
            BlockFace::North => BlockFace::South,
            BlockFace::South => BlockFace::North,
            BlockFace::West => BlockFace::East,
            BlockFace::East => BlockFace::West,
        }
    }
}

/// Queue of actions to execute.
#[derive(Debug, Default)]
pub struct ActionQueue {
    actions: VecDeque<Action>,
}

impl ActionQueue {
    pub fn new() -> Self {
        Self {
            actions: VecDeque::new(),
        }
    }

    /// Add an action to the queue.
    pub fn push(&mut self, action: Action) {
        self.actions.push_back(action);
    }

    /// Add multiple actions to the queue.
    pub fn extend(&mut self, actions: impl IntoIterator<Item = Action>) {
        for action in actions {
            self.push(action);
        }
    }

    /// Get the next action without removing it.
    pub fn peek(&self) -> Option<&Action> {
        self.actions.front()
    }

    /// Get and remove the next action.
    pub fn pop(&mut self) -> Option<Action> {
        self.actions.pop_front()
    }

    /// Clear the queue.
    pub fn clear(&mut self) {
        self.actions.clear();
    }

    /// Get the number of actions.
    pub fn len(&self) -> usize {
        self.actions.len()
    }

    /// Check if the queue is empty.
    pub fn is_empty(&self) -> bool {
        self.actions.is_empty()
    }

    /// Get all actions.
    pub fn iter(&self) -> impl Iterator<Item = &Action> {
        self.actions.iter()
    }
}

impl FromIterator<Action> for ActionQueue {
    fn from_iter<T: IntoIterator<Item = Action>>(iter: T) -> Self {
        let mut queue = ActionQueue::new();
        queue.extend(iter);
        queue
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_action_creation() {
        let pos = BlockPos::new(100, 64, 200);

        let action = Action::move_to(pos);
        assert_eq!(action.name(), "MoveTo");

        let action = Action::break_block(pos);
        assert_eq!(action.name(), "BreakBlock");

        let action = Action::chat("Hello!".to_string());
        assert_eq!(action.name(), "Chat");
    }

    #[test]
    fn test_block_face() {
        assert_eq!(BlockFace::North.opposite(), BlockFace::South);
        assert_eq!(BlockFace::Top.opposite(), BlockFace::Bottom);
        assert_eq!(BlockFace::West.opposite(), BlockFace::East);

        assert_eq!(BlockFace::from_u8(2), Some(BlockFace::North));
        assert_eq!(BlockFace::from_u8(6), None);
    }

    #[test]
    fn test_action_queue() {
        let mut queue = ActionQueue::new();

        assert!(queue.is_empty());

        queue.push(Action::chat("Hello".to_string()));
        queue.push(Action::chat("World".to_string()));

        assert_eq!(queue.len(), 2);
        assert!(!queue.is_empty());

        let first = queue.pop();
        assert!(first.is_some());
        assert_eq!(first.unwrap().name(), "Chat");

        assert_eq!(queue.len(), 1);
    }
}
