use crossterm::event::{self, Event, KeyCode};
use crossterm::terminal::{enable_raw_mode, disable_raw_mode, Clear, ClearType};
use crossterm::{
    execute,
    cursor::{MoveToColumn},
};
use std::io::{self, Write};
use crate::types::error::PlumError;
use crate::types::user_input::UserInput;
use crate::types::menu_options::MenuOptions;
use crate::styling::StyleTheme;

pub struct InputHandler;

impl InputHandler {
    pub fn new() -> Self {
        Self
    }

    pub fn capture(&self, menu_options: &MenuOptions, theme: &StyleTheme) -> Result<UserInput, PlumError> {
        enable_raw_mode()
            .map_err(|e| PlumError::new(&format!("raw mode failed: {e}")))?;

        let mut buffer = String::new();
        
        loop {
            self.render(&buffer, menu_options, theme)?;

            let Event::Key(key) = event::read()
                .map_err(|e| PlumError::new(&format!("read failed: {e}")))? else {
                continue;
            };

            match key.code {
                // editing
                KeyCode::Char(c) => buffer.push(c),
                KeyCode::Backspace => {
                    buffer.pop();
                }

                // submit
                KeyCode::Enter => {
                    disable_raw_mode().ok();
                    return self.submit(&buffer, menu_options);
                }

                // exit
                KeyCode::Esc => {
                    disable_raw_mode().ok();
                    return Ok(UserInput::new());
                }

                _ => {}
            }
        }
    }

    fn submit(
        &self,
        buffer: &str,
        _menu_options: &MenuOptions,
    ) -> Result<UserInput, PlumError> {
        let text = buffer.trim();
        if text.is_empty() {
            return Err(PlumError::new(&format!("input can't be empty")));
        }

        // Clear the current line fully (move to col 0 and clear)
        self.erase_current_line()?;

        Ok(UserInput::from_message(text.to_string()))
    }


    fn render(&self, buffer: &str, _menu_options: &MenuOptions, _theme: &StyleTheme) -> Result<(), PlumError> {
        let mut stdout = io::stdout();
        self.erase_current_line()?;
        write!(stdout, "> {buffer}")
            .map_err(|e| PlumError::new(&format!("write failed: {e}")))?;

        stdout
            .flush()
            .map_err(|e| PlumError::new(&format!("flush failed: {e}")))?;

        Ok(())
    }


    fn erase_current_line(&self) -> Result<(), PlumError> {
        let mut stdout = io::stdout();

        execute!(
            stdout,
            MoveToColumn(0),
            Clear(ClearType::CurrentLine)
        )
        .map_err(|e| PlumError::new(&format!("clear failed: {e}")))?;
        Ok(())
    }

}