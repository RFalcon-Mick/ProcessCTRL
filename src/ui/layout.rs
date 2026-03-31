use ratatui::prelude::*;
use ratatui::layout::{Constraint, Direction, Layout};

/// Main layout: [Dashboard | Process Table | Footer]
pub fn main_layout(area: Rect) -> (Rect, Rect, Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),  // Dashboard (stats)
            Constraint::Min(10),    // Process table
            Constraint::Length(2),  // Footer
        ])
        .split(area);

    (chunks[0], chunks[1], chunks[2])
}

/// Dashboard layout: [CPU | Memory | IO | GPU]
pub fn dashboard_layout(area: Rect) -> (Rect, Rect, Rect, Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
        ])
        .split(area);

    (chunks[0], chunks[1], chunks[2], chunks[3])
}

/// Detail layout: [Info | Charts | Controls | Footer]
pub fn detail_layout(area: Rect) -> (Rect, Rect, Rect, Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4),  // Process info
            Constraint::Length(10), // Sparklines / Charts
            Constraint::Min(8),    // Controls
            Constraint::Length(2),  // Footer
        ])
        .split(area);

    (chunks[0], chunks[1], chunks[2], chunks[3])
}

/// Sparkline area split: [CPU | MEM | IO | GPU]
pub fn sparkline_layout(area: Rect) -> (Rect, Rect, Rect, Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
        ])
        .split(area);

    (chunks[0], chunks[1], chunks[2], chunks[3])
}
