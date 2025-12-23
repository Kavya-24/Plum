use crate::state::{ApplicationState, AppState};
use crate::styling::StyleTheme;
use crate::types::{PlumError};
use crate::ui::{WelcomeScreen, ChatScreen};

pub struct UIRenderer;

impl UIRenderer {
    pub fn new() -> Self {
        UIRenderer
    }

    pub fn render(&self, state: &ApplicationState, theme: &StyleTheme) -> Result<(), PlumError> {
        let welcome_screen = WelcomeScreen::new();
        let chat_screen = ChatScreen::new();
        
        match state.current_state() {
            AppState::Welcome => {
                welcome_screen.render(state.menu_options().clone(), theme)?;
            }
            AppState::InputMode => {
                chat_screen.render(
                    state.message_history(),
                    state.user_input().message(),
                    theme,
                )?;
            }
            AppState::Processing => {
                // UI effect rendering state of when we are processing the user request
            }
        }
        Ok(())
    }
}
