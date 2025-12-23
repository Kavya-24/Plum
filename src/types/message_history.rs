use std::time::SystemTime;
use std::collections::HashMap;


/// Represents the role of a message sender
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageRole {
    User,
    Assistant,
    Thought,
    Artifact,
}


#[derive(Debug, Clone, Default)]
pub struct ContentBlock {
    pub text: String,
    pub context: Vec<HashMap<String, String>>,
}

/// Represents a single message in the conversation
#[derive(Debug, Clone)]
pub struct ConversationMessage {
    pub role: MessageRole,
    pub content: ContentBlock,
    pub timestamp: SystemTime,
}

/// Manages the conversation history
#[derive(Debug, Clone)]
pub struct MessageHistory {
    messages: Vec<ConversationMessage>,
}

impl MessageHistory {
    /// Creates a new empty message history
    pub fn new() -> Self {
        MessageHistory {
            messages: Vec::new(),
        }
    }

    pub fn add_message(&mut self, content_block: ContentBlock, role: MessageRole) {
        self.messages.push(ConversationMessage {
            role,
            content: content_block,
            timestamp: SystemTime::now(),
        });
    }

    pub fn get_all(&self) -> &[ConversationMessage] {
        &self.messages
    }

    pub fn get_last(&self) -> Option<&ConversationMessage> {
        self.messages.last()
    }

    pub fn clear(&mut self) {
        self.messages.clear();
    }
}

impl Default for MessageHistory {
    fn default() -> Self {
        Self::new()
    }
}