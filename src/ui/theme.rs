use ratatui::style::{Color, Modifier, Style};

// Background colors — use terminal default
pub const BG: Color = Color::Reset;
pub const BG_LIGHT: Color = Color::Reset;
pub const BG_HIGHLIGHT: Color = Color::DarkGray;
pub const BG_ALT: Color = Color::Reset;

// Foreground colors
pub const FG: Color = Color::White;
pub const FG_DIM: Color = Color::Gray;
pub const FG_BRIGHT: Color = Color::White;

// Accent colors (Catppuccin-inspired)
pub const ACCENT_CYAN: Color = Color::Rgb(137, 220, 235);
pub const ACCENT_GREEN: Color = Color::Rgb(166, 227, 161);
pub const ACCENT_YELLOW: Color = Color::Rgb(249, 226, 175);
pub const ACCENT_RED: Color = Color::Rgb(243, 139, 168);
pub const ACCENT_MAUVE: Color = Color::Rgb(203, 166, 247);
pub const ACCENT_BLUE: Color = Color::Rgb(137, 180, 250);
pub const ACCENT_PEACH: Color = Color::Rgb(250, 179, 135);
pub const ACCENT_TEAL: Color = Color::Rgb(148, 226, 213);

pub fn style_header() -> Style {
    Style::default()
        .fg(ACCENT_CYAN)
        .bg(BG_LIGHT)
        .add_modifier(Modifier::BOLD)
}

pub fn style_selected() -> Style {
    Style::default()
        .fg(FG_BRIGHT)
        .bg(BG_HIGHLIGHT)
        .add_modifier(Modifier::BOLD)
}

pub fn style_alt_row() -> Style {
    Style::default().fg(FG).bg(BG_ALT)
}

pub fn style_title() -> Style {
    Style::default()
        .fg(ACCENT_MAUVE)
        .add_modifier(Modifier::BOLD)
}

pub fn style_error() -> Style {
    Style::default()
        .fg(ACCENT_RED)
        .add_modifier(Modifier::BOLD)
}

pub fn style_status() -> Style {
    Style::default().fg(ACCENT_YELLOW)
}

pub fn usage_color(percent: f32) -> Color {
    if percent < 50.0 {
        ACCENT_GREEN
    } else if percent < 80.0 {
        ACCENT_YELLOW
    } else {
        ACCENT_RED
    }
}

pub fn gauge_style(percent: f32) -> Style {
    Style::default().fg(usage_color(percent)).bg(Color::DarkGray)
}

pub fn style_success() -> Style {
    Style::default()
        .fg(ACCENT_GREEN)
        .add_modifier(Modifier::BOLD)
}
