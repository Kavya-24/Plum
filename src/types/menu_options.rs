#[derive(Debug, Clone)]
pub struct MenuOption {
    pub text: String,
}

impl MenuOption {
    pub fn new(option_text: String) -> Self {
        Self {
            text: option_text
        }
    }
}

#[derive(Debug, Clone)]
pub struct MenuOptions {
    pub options: Vec<MenuOption>,
    pub selected_menu_option_idx: usize
}

impl Default for MenuOptions {
    fn default() -> Self {
        Self::new()
    }
}

impl MenuOptions {
    // Constructor
    pub fn new() -> Self {
        Self {
            options: Vec::new(),
            selected_menu_option_idx: usize::MAX
        }
    }

    pub fn welcome_options() -> Self {
        Self {
            options: [
                MenuOption::new("Brainstorm on Product Ideas".to_string()), 
                MenuOption::new("Find references".to_string())
            ].to_vec(),
            selected_menu_option_idx: 0
        }
    }

    // Add a single menu option
    pub fn add_option(&mut self, option: MenuOption) {
        self.options.push(option);
    }

    // Add multiple menu options at once
    pub fn add_options(&mut self, options: Vec<MenuOption>) {
        self.options.extend(options);
    }

    // Clear all menu options
    pub fn clear(&mut self) {
        self.options.clear();
    }

    // Check if empty
    pub fn is_empty(&self) -> bool {
        self.options.is_empty()
    }

    // Get length
    pub fn len(&self) -> usize {
        self.options.len()
    }

    // Get iterator
    pub fn iter(&self) -> impl Iterator<Item = &MenuOption> {
        self.options.iter()
    }

    // Index access
    pub fn get(&self, index: usize) -> Option<&MenuOption> {
        self.options.get(index)
    }

    pub fn selected_menu_option_idx(&self) -> usize {
        self.selected_menu_option_idx
    }
}
