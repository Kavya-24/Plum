use crate::styling::{StyleTheme, apply_style};
use crate::types::PlumError;
use crate::types::MenuOptions;

pub struct WelcomeScreen;

impl WelcomeScreen {
    pub fn new() -> Self {
        WelcomeScreen
    }

    pub fn render(&self, _menu_options: MenuOptions, theme: &StyleTheme) -> Result<(), PlumError> {
        Self::clear_terminal();
        
        println!("{}\n", Self::get_ascii_art());
        
        println!("{}\n", apply_style("Welcome to Plum", theme.heading));
        println!("{}\n", apply_style("Your AI-powered brainstorming and coding assistant", theme.body));
        println!();
        Ok(())
    }

    fn get_ascii_art() -> String {
        r#"
    ██████╗ ██╗     ██╗   ██╗███╗   ███╗
    ██╔══██╗██║     ██║   ██║████╗ ████║
    ██████╔╝██║     ██║   ██║██╔████╔██║
    ██╔═══╝ ██║     ██║   ██║██║╚██╔╝██║
    ██║     ███████╗╚██████╔╝██║ ╚═╝ ██║
    ╚═╝     ╚══════╝ ╚═════╝ ╚═╝     ╚═╝
        "#.to_string()
    }

    fn clear_terminal() {
        print!("\x1B[2J\x1B[1;1H");
    }
}
