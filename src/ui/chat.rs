use crate::styling::StyleTheme;
use crate::types::{PlumError, MessageHistory};
use crate::ui::message_display::MessageDisplay;

pub struct ChatScreen;

impl ChatScreen {
    pub fn new() -> Self {
        ChatScreen
    }

    pub fn render(
        &self,
        history: &MessageHistory,
        _buffer: &str,
        theme: &StyleTheme,
    ) -> Result<(), PlumError> {

        let message = history.get_last();
        if let Some(message) = message {
            let rendered = MessageDisplay::render_message(
            message.role,
            &message.content.text,
            theme,
        );
            println!("{}\n", rendered);
        }
    
        Ok(())
    }
}
