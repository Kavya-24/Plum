use crate::styling::{StyleTheme, apply_style, Color, apply_color};
use crate::types::message_history::MessageRole;

pub struct MessageDisplay;

impl MessageDisplay {
    pub fn render_message(
        role: MessageRole,
        text: &str,
        theme: &StyleTheme,
    ) -> String {
        match role {
            MessageRole::User => {
                let prefix = apply_color("You: ", Color::Purple);
                format!("{}{}", prefix, text)
            }
            MessageRole::Assistant => {
                let prefix = apply_color("Plum: ", Color::Purple);
                format!("{}{}", prefix, text)
            }
            MessageRole::Thought => {
                let prefix = apply_color("[Thinking] ", Color::Custom(8)); // Gray
                format!("{}{}", prefix, text)
            }
            MessageRole::Artifact => {
                apply_style(text, theme.accent)
            }
        }
    }
}
