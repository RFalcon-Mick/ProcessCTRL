use ratatui::prelude::*;
use ratatui::widgets::*;
use crate::app::state::{App, SortKey};
use crate::ui::theme;
use crate::utils::format;

pub fn render_process_table(f: &mut Frame, area: Rect, app: &App) {
    let header_defs: Vec<(&str, SortKey)> = vec![
        ("PID", SortKey::Pid),
        ("Name", SortKey::Name),
        ("CPU%", SortKey::Cpu),
        ("MEM", SortKey::Mem),
        ("IO R/s", SortKey::IoRead),
        ("IO W/s", SortKey::IoWrite),
        ("Nice", SortKey::Pid),
        ("IO Pri", SortKey::Pid),
        ("User", SortKey::Name),
    ];

    let header_cells: Vec<Cell> = header_defs
        .iter()
        .map(|(title, sort_key)| {
            // Check if this column is the active sort column
            let is_active = match (*title, &app.sort_by) {
                ("CPU%", SortKey::Cpu)
                | ("MEM", SortKey::Mem)
                | ("IO R/s", SortKey::IoRead)
                | ("IO W/s", SortKey::IoWrite)
                | ("PID", SortKey::Pid)
                | ("Name", SortKey::Name) => *sort_key == app.sort_by,
                _ => false,
            };

            let arrow = if is_active {
                if app.sort_ascending { " ▲" } else { " ▼" }
            } else {
                ""
            };
            let text = format!("{}{}", title, arrow);

            if is_active {
                Cell::from(text).style(
                    Style::default()
                        .fg(theme::ACCENT_YELLOW)
                        .add_modifier(Modifier::BOLD),
                )
            } else {
                Cell::from(text).style(theme::style_header())
            }
        })
        .collect();

    let header = Row::new(header_cells)
        .style(theme::style_header())
        .height(1);

    let rows: Vec<Row> = app
        .filtered_indices
        .iter()
        .enumerate()
        .map(|(i, &idx)| {
            let proc = &app.processes[idx];

            let cpu_style = Style::default().fg(theme::usage_color(proc.cpu_usage));
            let mem_percent = if app.mem_info.total > 0 {
                (proc.mem_rss as f32 / app.mem_info.total as f32) * 100.0
            } else {
                0.0
            };
            let mem_style = Style::default().fg(theme::usage_color(mem_percent));

            let cells = vec![
                Cell::from(format!("{}", proc.pid))
                    .style(Style::default().fg(theme::FG_DIM)),
                Cell::from({
                    let frozen = app.frozen_pids.contains(&proc.pid);
                    if frozen {
                        format!("❄ {}", proc.name)
                    } else {
                        proc.name.clone()
                    }
                })
                    .style(if app.frozen_pids.contains(&proc.pid) {
                        Style::default().fg(theme::ACCENT_CYAN).add_modifier(Modifier::BOLD)
                    } else {
                        Style::default().fg(theme::FG)
                    }),
                Cell::from(format::format_percent(proc.cpu_usage)).style(cpu_style),
                Cell::from(format::format_bytes(proc.mem_rss)).style(mem_style),
                Cell::from(format::format_rate(proc.io_read_rate))
                    .style(Style::default().fg(theme::ACCENT_GREEN)),
                Cell::from(format::format_rate(proc.io_write_rate))
                    .style(Style::default().fg(theme::ACCENT_RED)),
                Cell::from(format!("{}", proc.nice))
                    .style(Style::default().fg(theme::ACCENT_MAUVE)),
                Cell::from(format!("{}", proc.io_class))
                    .style(Style::default().fg(theme::ACCENT_TEAL)),
                Cell::from(proc.user.clone())
                    .style(Style::default().fg(theme::FG_DIM)),
            ];

            let base_style = if i % 2 == 0 {
                Style::default().bg(theme::BG)
            } else {
                theme::style_alt_row()
            };

            Row::new(cells).style(base_style).height(1)
        })
        .collect();

    let block = Block::bordered()
        .title(" Process List ")
        .title_style(theme::style_title())
        .border_style(Style::default().fg(theme::ACCENT_BLUE));

    let widths = [
        Constraint::Length(8),   // PID
        Constraint::Min(15),     // Name
        Constraint::Length(8),   // CPU%
        Constraint::Length(9),   // MEM
        Constraint::Length(10),  // IO R/s
        Constraint::Length(10),  // IO W/s
        Constraint::Length(5),   // Nice
        Constraint::Length(7),   // IO Pri
        Constraint::Length(10),  // User
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(block)
        .row_highlight_style(theme::style_selected())
        .highlight_symbol("▶ ");

    let mut state = TableState::default();
    state.select(Some(app.selected_index));
    f.render_stateful_widget(table, area, &mut state);
}
