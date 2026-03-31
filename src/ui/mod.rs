pub mod theme;
pub mod layout;
pub mod dashboard;
pub mod process_table;
pub mod detail;
pub mod footer;
pub mod gpu;

use ratatui::prelude::*;
use ratatui::widgets::{Block, Clear, List, ListItem};
use crate::app::state::{App, Mode, SIGNAL_OPTIONS};

pub fn draw(f: &mut Frame, app: &App) {
    let area = f.area();

    match app.mode {
        Mode::List | Mode::Search => draw_main(f, app),
        Mode::Detail => detail::render_detail(f, area, app),
        Mode::Signal => {
            draw_main(f, app);
            draw_signal_popup(f, area, app);
        }
    }
}

fn draw_main(f: &mut Frame, app: &App) {
    let area = f.area();
    let (dash_area, table_area, footer_area) = layout::main_layout(area);

    dashboard::render_dashboard(f, dash_area, app);
    process_table::render_process_table(f, table_area, app);
    footer::render_footer(f, footer_area, app);
}

fn draw_signal_popup(f: &mut Frame, area: Rect, app: &App) {
    let pid = app.selected_pid().unwrap_or(0);

    let popup_width = 35u16;
    let popup_height = (SIGNAL_OPTIONS.len() as u16) + 4;
    let x = area.width.saturating_sub(popup_width) / 2;
    let y = area.height.saturating_sub(popup_height) / 2;
    let popup_area = Rect::new(
        x,
        y,
        popup_width.min(area.width),
        popup_height.min(area.height),
    );

    f.render_widget(Clear, popup_area);

    let block = Block::bordered()
        .title(format!(" Send Signal to PID {} ", pid))
        .title_style(theme::style_title())
        .border_style(Style::default().fg(theme::ACCENT_RED));

    let items: Vec<ListItem> = SIGNAL_OPTIONS
        .iter()
        .enumerate()
        .map(|(i, (sig, name))| {
            let style = if i == app.signal_index {
                Style::default()
                    .fg(theme::FG_BRIGHT)
                    .bg(theme::BG_HIGHLIGHT)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme::FG)
            };
            let marker = if i == app.signal_index {
                "▶ "
            } else {
                "  "
            };
            ListItem::new(format!("{}{} ({})", marker, name, sig)).style(style)
        })
        .collect();

    let list = List::new(items).block(block);
    f.render_widget(list, popup_area);
}
