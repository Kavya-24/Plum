use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputType {
    TextMessage, 
    Exit,
}


#[derive(Debug, Clone)]
pub struct UserInput {
    pub text: String,
    pub input_type: InputType,
    pub resources: Vec<HashMap<String, String>>
}

impl UserInput {
    pub fn new() -> Self {
        Self {
            text: String::new(),
            input_type: InputType::TextMessage,
            resources: Vec::new(),
        }
    }

    pub fn from_message(text: String) -> Self {
        Self {
            text: text,
            input_type: InputType::TextMessage,
            resources: Vec::new(),
        }
    }

    pub fn message(&self) -> &str {
        &self.text
    }
}
