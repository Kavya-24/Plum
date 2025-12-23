/// Styling system for visual customization

/// Color enum for text styling
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    Purple,
    White,
    Custom(u8), // ANSI color code
}

/// Text size enum for heading levels
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextSize {
    H1,
    H2,
    H3,
    H4,
    H5,
    H6,
}

/// Font style enum for text formatting
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontStyle {
    Normal,
    Bold,
    Italic,
}

/// Style struct combining color, size, and font
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style {
    pub color: Color,
    pub size: TextSize,
    pub font: FontStyle,
}

impl Style {
    /// Creates a new style with the given properties
    pub fn new(color: Color, size: TextSize, font: FontStyle) -> Self {
        Style { color, size, font }
    }
}

/// Style theme for managing multiple styles
#[derive(Debug, Clone)]
pub struct StyleTheme {
    pub heading: Style,
    pub body: Style,
    pub accent: Style,
    pub selected_menu_item: Style,
}

impl StyleTheme {
    /// Creates the default theme with purple branding
    pub fn default() -> Self {
        StyleTheme {
            heading: Style::new(Color::Purple, TextSize::H5, FontStyle::Bold),
            body: Style::new(Color::White, TextSize::H6, FontStyle::Normal),
            accent: Style::new(Color::Purple, TextSize::H6, FontStyle::Normal),
            selected_menu_item: Style::new(Color::Purple, TextSize::H4, FontStyle::Bold),
        }
    }
}

/// Apply ANSI color codes to text
pub fn apply_color(text: &str, color: Color) -> String {
    match color {
        Color::Purple => format!("\x1b[35m{}\x1b[0m", text),
        Color::White => format!("\x1b[37m{}\x1b[0m", text),
        Color::Custom(code) => format!("\x1b[38;5;{}m{}\x1b[0m", code, text),
    }
}

/// Apply text size formatting (heading levels)
pub fn apply_text_size(text: &str, size: TextSize) -> String {
    match size {
        TextSize::H1 => format!("\x1b[1m{}\x1b[0m", text), // Bold for H1
        TextSize::H2 => format!("\x1b[1m{}\x1b[0m", text), // Bold for H2
        TextSize::H3 => format!("\x1b[1m{}\x1b[0m", text), // Bold for H3
        TextSize::H4 => format!("\x1b[1m{}\x1b[0m", text), // Bold for H4
        TextSize::H5 => format!("\x1b[1m{}\x1b[0m", text), // Bold for H5
        TextSize::H6 => text.to_string(),                   // Normal for H6
    }
}

/// Apply font style to text
pub fn apply_font_style(text: &str, style: FontStyle) -> String {
    match style {
        FontStyle::Normal => text.to_string(),
        FontStyle::Bold => format!("\x1b[1m{}\x1b[0m", text),
        FontStyle::Italic => format!("\x1b[3m{}\x1b[0m", text),
    }
}

/// Apply a complete style to text (combining color, size, and font)
pub fn apply_style(text: &str, style: Style) -> String {
    let mut result = text.to_string();
    
    // Apply font style first
    result = apply_font_style(&result, style.font);
    
    // Apply text size
    result = apply_text_size(&result, style.size);
    
    // Apply color last
    result = apply_color(&result, style.color);
    
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_selected_menu_item_style_is_bold() {
        let theme = StyleTheme::default();
        assert_eq!(theme.selected_menu_item.font, FontStyle::Bold);
    }

    #[test]
    fn test_selected_menu_item_style_is_larger_than_body() {
        let theme = StyleTheme::default();
        // H4 is larger than H6 (body)
        assert!(matches!(theme.selected_menu_item.size, TextSize::H4));
        assert!(matches!(theme.body.size, TextSize::H6));
    }

    #[test]
    fn test_selected_menu_item_style_has_accent_color() {
        let theme = StyleTheme::default();
        assert_eq!(theme.selected_menu_item.color, Color::Purple);
    }

    #[test]
    fn test_apply_style_includes_bold_formatting() {
        let style = Style::new(Color::White, TextSize::H6, FontStyle::Bold);
        let styled = apply_style("test", style);
        // Bold ANSI code is \x1b[1m
        assert!(styled.contains("\x1b[1m"));
    }

    #[test]
    fn test_apply_style_includes_color_formatting() {
        let style = Style::new(Color::Purple, TextSize::H6, FontStyle::Normal);
        let styled = apply_style("test", style);
        // Purple ANSI code is \x1b[35m
        assert!(styled.contains("\x1b[35m"));
    }

    #[test]
    fn test_selected_menu_item_style_application() {
        let theme = StyleTheme::default();
        let text = "Option 1";
        let styled = apply_style(text, theme.selected_menu_item);
        
        // Should contain bold formatting
        assert!(styled.contains("\x1b[1m"));
        // Should contain purple color
        assert!(styled.contains("\x1b[35m"));
        // Should contain reset code
        assert!(styled.contains("\x1b[0m"));
    }

    #[test]
    fn test_unselected_menu_item_style_is_normal() {
        let theme = StyleTheme::default();
        let text = "Option 1";
        let styled = apply_style(text, theme.body);
        
        // Body style should not have bold
        assert_eq!(theme.body.font, FontStyle::Normal);
    }
}