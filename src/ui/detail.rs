use ratatui::prelude::*;
use ratatui::widgets::*;
use crate::app::state::{App, DetailField};
use crate::model::process::IoClass;
use crate::ui::theme;
use crate::utils::format;

pub fn render_detail(f: &mut Frame, area: Rect, app: &App) {
    let proc = match app.selected_process() {
        Some(p) => p,
        None => {
            let msg = Paragraph::new("No process selected")
                .alignment(Alignment::Center)
                .style(theme::style_error());
            f.render_widget(msg, area);
            return;
        }
    };

    let (info_area, chart_area, ctrl_area, footer_area) =
        crate::ui::layout::detail_layout(area);

    // Process info bar
    render_info(f, info_area, proc);

    // Sparkline charts
    render_charts(f, chart_area, app);

    // Controls
    render_controls(f, ctrl_area, app, proc);

    // Footer
    crate::ui::footer::render_detail_footer(f, footer_area, app);
}

fn render_info(f: &mut Frame, area: Rect, proc: &crate::model::process::ProcessInfo) {
    let block = Block::bordered()
        .title(format!(" PID {} — {} ", proc.pid, proc.name))
        .title_style(theme::style_title())
        .border_style(Style::default().fg(theme::ACCENT_MAUVE));

    let info = Line::from(vec![
        Span::styled("User: ", Style::default().fg(theme::FG_DIM)),
        Span::styled(&proc.user, Style::default().fg(theme::ACCENT_CYAN)),
        Span::raw("  │  "),
        Span::styled("State: ", Style::default().fg(theme::FG_DIM)),
        Span::styled(
            format!("{}", proc.state),
            Style::default().fg(theme::ACCENT_GREEN),
        ),
        Span::raw("  │  "),
        Span::styled("CPU: ", Style::default().fg(theme::FG_DIM)),
        Span::styled(
            format::format_percent(proc.cpu_usage),
            Style::default().fg(theme::usage_color(proc.cpu_usage)),
        ),
        Span::raw("  │  "),
        Span::styled("MEM: ", Style::default().fg(theme::FG_DIM)),
        Span::styled(
            format::format_bytes(proc.mem_rss),
            Style::default().fg(theme::ACCENT_GREEN),
        ),
        Span::raw("  │  "),
        Span::styled("IO: ", Style::default().fg(theme::FG_DIM)),
        Span::styled(
            format!(
                "R:{} W:{}",
                format::format_rate(proc.io_read_rate),
                format::format_rate(proc.io_write_rate)
            ),
            Style::default().fg(theme::ACCENT_PEACH),
        ),
        Span::raw("  │  "),
        Span::styled("GPU: ", Style::default().fg(theme::FG_DIM)),
        Span::styled(
            match proc.gpu_memory_bytes {
                Some(mem) => format!("GPU{} {}", proc.gpu_index.unwrap_or(0), format::format_bytes(mem)),
                None => "N/A".to_string(),
            },
            Style::default().fg(theme::ACCENT_MAUVE),
        ),
    ]);

    let paragraph = Paragraph::new(vec![Line::from(""), info])
        .block(block);

    f.render_widget(paragraph, area);
}

fn render_charts(f: &mut Frame, area: Rect, app: &App) {
    let (cpu_area, mem_area, io_area, gpu_area) = crate::ui::layout::sparkline_layout(area);

    let cpu_block = Block::bordered()
        .title(" CPU History ")
        .title_style(Style::default().fg(theme::ACCENT_CYAN))
        .border_style(
            Style::default()
                .fg(theme::ACCENT_CYAN)
                .add_modifier(Modifier::DIM),
        );

    let cpu_sparkline = Sparkline::default()
        .block(cpu_block)
        .data(&app.detail_cpu_history)
        .max(100)
        .style(Style::default().fg(theme::ACCENT_CYAN));

    f.render_widget(cpu_sparkline, cpu_area);

    let mem_block = Block::bordered()
        .title(" MEM (MB) ")
        .title_style(Style::default().fg(theme::ACCENT_GREEN))
        .border_style(
            Style::default()
                .fg(theme::ACCENT_GREEN)
                .add_modifier(Modifier::DIM),
        );

    let max_mem = app
        .detail_mem_history
        .iter()
        .copied()
        .max()
        .unwrap_or(100)
        .max(1);
    let mem_sparkline = Sparkline::default()
        .block(mem_block)
        .data(&app.detail_mem_history)
        .max(max_mem)
        .style(Style::default().fg(theme::ACCENT_GREEN));

    f.render_widget(mem_sparkline, mem_area);

    // IO chart with two lines: read (cyan) and write (peach)
    render_io_chart(f, io_area, app);

    // GPU memory sparkline
    render_gpu_sparkline(f, gpu_area, app);
}

fn render_io_chart(f: &mut Frame, area: Rect, app: &App) {
    let read_data: Vec<(f64, f64)> = app.detail_io_read_history.iter()
        .enumerate()
        .map(|(i, &v)| (i as f64, v as f64))
        .collect();
    let write_data: Vec<(f64, f64)> = app.detail_io_write_history.iter()
        .enumerate()
        .map(|(i, &v)| (i as f64, v as f64))
        .collect();

    let max_y = app.detail_io_read_history.iter()
        .chain(app.detail_io_write_history.iter())
        .copied()
        .max()
        .unwrap_or(10)
        .max(1) as f64;
    // Add 20% headroom for Y axis
    let y_upper = (max_y * 1.2).max(10.0);

    let x_max = 60.0;

    let datasets = vec![
        Dataset::default()
            .name("R")
            .marker(ratatui::symbols::Marker::Braille)
            .graph_type(GraphType::Line)
            .style(Style::default().fg(theme::ACCENT_CYAN))
            .data(&read_data),
        Dataset::default()
            .name("W")
            .marker(ratatui::symbols::Marker::Braille)
            .graph_type(GraphType::Line)
            .style(Style::default().fg(theme::ACCENT_PEACH))
            .data(&write_data),
    ];

    let y_label_top = if y_upper >= 1024.0 {
        format!("{:.0}M", y_upper / 1024.0)
    } else {
        format!("{:.0}K", y_upper)
    };

    let chart = Chart::new(datasets)
        .block(
            Block::bordered()
                .title(" IO (KB/s) R/W ")
                .title_style(Style::default().fg(theme::ACCENT_PEACH))
                .border_style(
                    Style::default()
                        .fg(theme::ACCENT_PEACH)
                        .add_modifier(Modifier::DIM),
                ),
        )
        .x_axis(Axis::default()
            .bounds([0.0, x_max]))
        .y_axis(Axis::default()
            .bounds([0.0, y_upper])
            .labels(vec![
                Span::styled("0", Style::default().fg(theme::FG_DIM)),
                Span::styled(y_label_top, Style::default().fg(theme::FG_DIM)),
            ]));

    f.render_widget(chart, area);
}

fn render_gpu_sparkline(f: &mut Frame, area: Rect, app: &App) {
    let block = Block::bordered()
        .title(" GPU MEM (MB) ")
        .title_style(Style::default().fg(theme::ACCENT_MAUVE))
        .border_style(
            Style::default()
                .fg(theme::ACCENT_MAUVE)
                .add_modifier(Modifier::DIM),
        );

    if app.gpu_devices.is_empty() {
        let text = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                " N/A",
                Style::default().fg(theme::FG_DIM),
            )),
        ])
        .block(block);
        f.render_widget(text, area);
        return;
    }

    let max_gpu = app.detail_gpu_history.iter().copied().max().unwrap_or(100).max(1);
    let gpu_sparkline = Sparkline::default()
        .block(block)
        .data(&app.detail_gpu_history)
        .max(max_gpu)
        .style(Style::default().fg(theme::ACCENT_MAUVE));

    f.render_widget(gpu_sparkline, area);
}

fn render_controls(
    f: &mut Frame,
    area: Rect,
    app: &App,
    proc: &crate::model::process::ProcessInfo,
) {
    let block = Block::bordered()
        .title(" ■ Controls (←→ Adjust, Enter Apply) ")
        .title_style(theme::style_title())
        .border_style(Style::default().fg(theme::ACCENT_BLUE));

    let inner = block.inner(area);
    f.render_widget(block, area);

    // Resolve display values: pending overrides actual
    let display_nice = app.pending_nice.unwrap_or(proc.nice);
    let display_io_class = app.pending_io_class.unwrap_or(proc.io_class);
    let display_mem_high = if app.pending_mem_high.is_some() {
        app.pending_mem_high
    } else {
        proc.cgroup_mem_high
    };
    let display_mem_max = if app.pending_mem_max.is_some() {
        app.pending_mem_max
    } else {
        proc.cgroup_mem_max
    };

    let nice_modified = app.pending_nice.is_some();
    let io_class_modified = app.pending_io_class.is_some();
    let mem_high_modified = app.pending_mem_high.is_some();
    let mem_max_modified = app.pending_mem_max.is_some();
    let is_frozen = app.frozen_pids.contains(&proc.pid);

    let fields: Vec<(DetailField, &str, String, bool)> = vec![
        (
            DetailField::Nice,
            "CPU Priority",
            format!("◀  {}  ▶", nice_label(display_nice)),
            nice_modified,
        ),
        (
            DetailField::IoClass,
            "IO Class",
            format!("◀  {}  ▶", io_class_name(&display_io_class)),
            io_class_modified,
        ),
        (
            DetailField::IoLevel,
            "IO Level",
            format!("◀  {}  ▶", display_io_class.level()),
            io_class_modified,
        ),
        (
            DetailField::MemHigh,
            "Memory High (soft)",
            format!(
                "◀  {}  ▶",
                format_pending_mem(display_mem_high)
            ),
            mem_high_modified,
        ),
        (
            DetailField::MemMax,
            "Memory Max (hard)",
            format!(
                "◀  {}  ▶",
                format_pending_mem(display_mem_max)
            ),
            mem_max_modified,
        ),
        (
            DetailField::Freeze,
            if is_frozen { "▶ Unfreeze" } else { "▶ Freeze" },
            if is_frozen { "[Enter] Resume (SIGCONT)".to_string() } else { "[Enter] Freeze (SIGSTOP)".to_string() },
            false,
        ),
        (
            DetailField::Terminate,
            "▶ Terminate",
            "[Enter] Terminate (SIGTERM)".to_string(),
            false,
        ),
    ];

    let rows: Vec<Line> = fields
        .iter()
        .map(|(field, label, value, modified)| {
            let is_selected = app.detail_focus == *field;
            let is_action = field.is_action();
            let indicator = if is_selected { "▶ " } else { "  " };

            let label_style = if is_action && is_selected {
                if *field == DetailField::Terminate {
                    Style::default().fg(theme::ACCENT_RED).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(theme::ACCENT_CYAN).add_modifier(Modifier::BOLD)
                }
            } else if is_action {
                if *field == DetailField::Terminate {
                    Style::default().fg(theme::ACCENT_RED)
                } else {
                    Style::default().fg(theme::ACCENT_CYAN)
                }
            } else if is_selected {
                Style::default()
                    .fg(theme::ACCENT_YELLOW)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme::FG_DIM)
            };

            // Show modified values in a distinct color
            let value_style = if is_action {
                if is_selected {
                    Style::default().fg(theme::FG_BRIGHT).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(theme::FG_DIM)
                }
            } else if *modified && is_selected {
                Style::default()
                    .fg(theme::ACCENT_YELLOW)
                    .add_modifier(Modifier::BOLD)
            } else if *modified {
                Style::default()
                    .fg(theme::ACCENT_YELLOW)
            } else if is_selected {
                Style::default()
                    .fg(theme::FG_BRIGHT)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme::FG)
            };

            let indicator_style = if is_selected {
                Style::default().fg(theme::ACCENT_CYAN)
            } else {
                Style::default().fg(Color::Reset)
            };

            let mod_marker = if *modified { " *" } else { "" };

            Line::from(vec![
                Span::styled(indicator, indicator_style),
                Span::styled(format!("{:<22}", label), label_style),
                Span::styled(value, value_style),
                Span::styled(mod_marker, Style::default().fg(theme::ACCENT_YELLOW)),
            ])
        })
        .collect();

    let paragraph = Paragraph::new(rows);

    f.render_widget(paragraph, inner);
}

fn format_pending_mem(val: Option<u64>) -> String {
    match val {
        None | Some(0) => "Unlimited".to_string(),
        Some(v) => format::format_bytes(v),
    }
}

fn io_class_name(class: &IoClass) -> &'static str {
    match class {
        IoClass::None => "None",
        IoClass::BestEffort(_) => "Best Effort",
        IoClass::Idle => "Idle",
        IoClass::Realtime(_) => "Realtime",
    }
}

fn nice_label(nice: i32) -> String {
    let label = if nice <= -15 {
        "Very High"
    } else if nice <= -5 {
        "High"
    } else if nice <= 4 {
        "Normal"
    } else if nice <= 14 {
        "Low"
    } else {
        "Very Low"
    };
    format!("{} ({})", label, nice)
}
