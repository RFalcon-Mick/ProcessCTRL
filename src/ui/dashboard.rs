use ratatui::prelude::*;
use ratatui::widgets::*;
use crate::app::state::App;
use crate::ui::theme;
use crate::utils::format;

pub fn render_dashboard(f: &mut Frame, area: Rect, app: &App) {
    let (cpu_area, mem_area, io_area, gpu_area) = crate::ui::layout::dashboard_layout(area);

    render_cpu_gauge(f, cpu_area, app);
    render_mem_gauge(f, mem_area, app);
    render_io_panel(f, io_area, app);
    crate::ui::gpu::render_gpu_gauge(f, gpu_area, app);
}

fn render_cpu_gauge(f: &mut Frame, area: Rect, app: &App) {
    let percent = app.cpu_usage.clamp(0.0, 100.0);
    let label = format!("{:.1}%", percent);

    let block = Block::bordered()
        .title(" ■ CPU ")
        .title_style(Style::default().fg(theme::ACCENT_CYAN).add_modifier(Modifier::BOLD))
        .border_style(Style::default().fg(theme::ACCENT_CYAN));

    let gauge = Gauge::default()
        .block(block)
        .gauge_style(theme::gauge_style(percent))
        .ratio((percent as f64 / 100.0).clamp(0.0, 1.0))
        .label(Span::styled(
            label,
            Style::default()
                .fg(theme::FG_BRIGHT)
                .add_modifier(Modifier::BOLD),
        ));

    f.render_widget(gauge, area);
}

fn render_mem_gauge(f: &mut Frame, area: Rect, app: &App) {
    let percent = app.mem_info.usage_percent().clamp(0.0, 100.0);
    let used = format::format_bytes(app.mem_info.used());
    let total = format::format_bytes(app.mem_info.total);
    let label = format!("{}/{} ({:.1}%)", used, total, percent);

    let block = Block::bordered()
        .title(" ■ MEM ")
        .title_style(Style::default().fg(theme::ACCENT_GREEN).add_modifier(Modifier::BOLD))
        .border_style(Style::default().fg(theme::ACCENT_GREEN));

    let gauge = Gauge::default()
        .block(block)
        .gauge_style(theme::gauge_style(percent))
        .ratio((percent as f64 / 100.0).clamp(0.0, 1.0))
        .label(Span::styled(
            label,
            Style::default()
                .fg(theme::FG_BRIGHT)
                .add_modifier(Modifier::BOLD),
        ));

    f.render_widget(gauge, area);
}

fn render_io_panel(f: &mut Frame, area: Rect, app: &App) {
    let read_rate = format::format_rate(app.disk_read_rate);
    let write_rate = format::format_rate(app.disk_write_rate);

    let block = Block::bordered()
        .title(" ■ DISK I/O ")
        .title_style(Style::default().fg(theme::ACCENT_PEACH).add_modifier(Modifier::BOLD))
        .border_style(Style::default().fg(theme::ACCENT_PEACH));

    let text = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "  ▲ Read:  ",
                Style::default().fg(theme::ACCENT_GREEN),
            ),
            Span::styled(
                &read_rate,
                Style::default()
                    .fg(theme::FG_BRIGHT)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "  ▼ Write: ",
                Style::default().fg(theme::ACCENT_RED),
            ),
            Span::styled(
                &write_rate,
                Style::default()
                    .fg(theme::FG_BRIGHT)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
    ];

    let paragraph = Paragraph::new(text)
        .block(block);

    f.render_widget(paragraph, area);
}
