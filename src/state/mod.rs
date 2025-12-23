use crate::types::{MessageHistory, MessageRole, ContentBlock, UserInput, MenuOptions};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppState {
    Welcome,
    Processing,
    InputMode,
}


#[derive(Debug, Clone)]
pub struct ApplicationState {
    current_state: AppState,
    menu_options: MenuOptions,
    user_input: UserInput,
    message_history: MessageHistory,
}

impl ApplicationState {
    pub fn new(menu_options: MenuOptions) -> Self {
        ApplicationState {
            current_state: AppState::Welcome,
            menu_options: menu_options,
            user_input: UserInput::new(),
            message_history: MessageHistory::new(),
        }
    }

    /// Gets the current state
    pub fn current_state(&self) -> AppState {
        self.current_state
    }

    /// Transitions to a new state
    pub fn transition_to(&mut self, new_state: AppState) {
        self.current_state = new_state;
    }

    /// Sets the menu options
    pub fn set_menu_options(&mut self, options: MenuOptions) {
        self.menu_options = options;
    }

    /// Gets the menu options
    pub fn menu_options(&self) -> &MenuOptions {
        &self.menu_options
    }

    /// Gets the user input
    pub fn user_input(&self) -> &UserInput {
        &self.user_input
    }

    /// Sets the user input
    pub fn set_user_input(&mut self, input: UserInput) {
        self.user_input = input;
    }

    /// Adds content to message_history
    pub fn add_message_to_history(&mut self, content_block: ContentBlock, role: MessageRole ) {
        self.message_history.add_message(content_block, role);
    }

    /// Gets the message_history
    pub fn message_history(&self) -> &MessageHistory {
        &self.message_history
    }
}