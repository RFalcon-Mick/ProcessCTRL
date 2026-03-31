use ratatui::prelude::*;
use ratatui::widgets::*;
use crate::app::state::{App, Mode};
use crate::ui::theme;

pub fn render_footer(f: &mut Frame, area: Rect, app: &App) {
    match app.mode {
        Mode::List => render_list_footer(f, area, app),
        Mode::Detail => render_detail_footer(f, area, app),
        Mode::Search => render_search_footer(f, area, app),
        Mode::Signal => render_signal_footer(f, area, app),
    }
}

fn render_list_footer(f: &mut Frame, area: Rect, app: &App) {
    let keys = vec![
        ("↑↓", "Select"),
        ("Enter", "Detail"),
        ("/", "Search"),
        ("1-4", "Sort"),
        ("K", "Signal"),
        ("q", "Quit"),
    ];
    render_key_bar(f, area, &keys, app);
}

pub fn render_detail_footer(f: &mut Frame, area: Rect, app: &App) {
    let keys = vec![
        ("↑↓", "Select field"),
        ("←→", "Adjust"),
        ("Enter", "Apply"),
        ("K", "Signal"),
        ("Esc", "Back"),
    ];
    render_key_bar(f, area, &keys, app);
}

fn render_search_footer(f: &mut Frame, area: Rect, app: &App) {
    let search_line = Line::from(vec![
        Span::styled(
            " Search: ",
            Style::default()
                .fg(theme::ACCENT_YELLOW)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(&app.search_query, Style::default().fg(theme::FG_BRIGHT)),
        Span::styled("█", Style::default().fg(theme::ACCENT_CYAN)),
        Span::raw("  "),
        Span::styled(
            "[Enter] Apply  [Esc] Cancel",
            Style::default().fg(theme::FG_DIM),
        ),
    ]);

    let status = status_line(app);
    let text = vec![search_line, status];

    let paragraph = Paragraph::new(text).style(Style::default().bg(theme::BG_LIGHT));

    f.render_widget(paragraph, area);
}

fn render_signal_footer(f: &mut Frame, area: Rect, app: &App) {
    let keys = vec![
        ("↑↓", "Select signal"),
        ("Enter", "Send"),
        ("Esc", "Cancel"),
    ];
    render_key_bar(f, area, &keys, app);
}

fn render_key_bar(f: &mut Frame, area: Rect, keys: &[(&str, &str)], app: &App) {
    let mut spans = Vec::new();
    spans.push(Span::raw(" "));

    for (i, (key, desc)) in keys.iter().enumerate() {
        if i > 0 {
            spans.push(Span::styled(
                " │ ",
                Style::default().fg(theme::FG_DIM),
            ));
        }
        spans.push(Span::styled(
            format!(" {} ", key),
            Style::default()
                .fg(theme::BG)
                .bg(theme::ACCENT_CYAN)
                .add_modifier(Modifier::BOLD),
        ));
        spans.push(Span::styled(
            format!(" {} ", desc),
            Style::default().fg(theme::FG_DIM),
        ));
    }

    let key_line = Line::from(spans);
    let status = status_line(app);
    let text = vec![key_line, status];

    let paragraph = Paragraph::new(text).style(Style::default().bg(theme::BG_LIGHT));

    f.render_widget(paragraph, area);
}

fn status_line(app: &App) -> Line<'static> {
    // Show confirm_flash with appropriate color (green=success, red=error)
    if let Some((success, _instant)) = &app.confirm_flash {
        if let Some((msg, _)) = &app.status_msg {
            let (icon, style) = if *success {
                (" ● ", theme::style_success())
            } else {
                (" ● ", theme::style_error())
            };
            return Line::from(vec![
                Span::styled(icon, style),
                Span::styled(msg.clone(), style),
            ]);
        }
    }
    if let Some((msg, _)) = &app.status_msg {
        Line::from(vec![
            Span::styled(" ● ", Style::default().fg(theme::ACCENT_YELLOW)),
            Span::styled(msg.clone(), theme::style_status()),
        ])
    } else {
        Line::from("")
    }
}
