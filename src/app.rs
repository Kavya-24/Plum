use crate::state::{ApplicationState, AppState};
use crate::terminal::{InputHandler};
use crate::styling::StyleTheme;
use crate::types::{PlumError, MenuOptions, ContentBlock, MessageRole};
use crate::ui::UIRenderer;


pub struct Application {
    state: ApplicationState,
    theme: StyleTheme,
    input_handler: InputHandler,
    renderer: UIRenderer,
}

impl Application {
    pub fn new() -> Self {
        let menu_options = MenuOptions::welcome_options();
        let mut app = Application {
            state: ApplicationState::new(menu_options),
            theme: StyleTheme::default(),
            input_handler: InputHandler::new(),
            renderer: UIRenderer::new(),
        };

        app.initialize();

        app
    }

    fn initialize(&mut self) {
        self.theme = StyleTheme::default();
        self.state.transition_to(AppState::Welcome);
    }

    pub fn state(&self) -> &ApplicationState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut ApplicationState {
        &mut self.state
    }

    pub fn theme(&self) -> &StyleTheme {
        &self.theme
    }

    pub fn run(&mut self) -> Result<(), PlumError> {

        loop {
            self.renderer.render(&self.state, &self.theme)?;
            self.state.transition_to(AppState::InputMode);
            let user_input = self.input_handler.capture(self.state.menu_options(), &self.theme)?;
            match user_input.text.as_str() {
                "exit()" => break,
                _ => {
                    // Add user message to history
                    self.state.add_message_to_history(
                        ContentBlock {
                            text: user_input.text.clone(),
                            context: user_input.resources.clone(),
                        },
                        MessageRole::User,
                    );
                }
            }
        }
        Ok(())
    }
}

impl Default for Application {
    fn default() -> Self {
        Self::new()
    }
}