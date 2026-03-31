use ratatui::prelude::*;
use ratatui::widgets::*;
use crate::app::state::App;
use crate::ui::theme;
use crate::utils::format;

pub fn render_gpu_gauge(f: &mut Frame, area: Rect, app: &App) {
    if app.gpu_devices.is_empty() {
        let block = Block::bordered()
            .title(" ■ GPU ")
            .title_style(Style::default().fg(theme::ACCENT_MAUVE).add_modifier(Modifier::BOLD))
            .border_style(Style::default().fg(theme::ACCENT_MAUVE));

        let text = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                "  No GPU detected",
                Style::default().fg(theme::FG_DIM),
            )),
        ])
        .block(block);

        f.render_widget(text, area);
        return;
    }

    // Aggregate across all GPUs
    let avg_util: f32 = app.gpu_devices.iter().map(|d| d.utilization).sum::<f32>()
        / app.gpu_devices.len() as f32;
    let total_used: u64 = app.gpu_devices.iter().map(|d| d.memory_used_bytes).sum();
    let total_mem: u64 = app.gpu_devices.iter().map(|d| d.memory_total_bytes).sum();

    let percent = avg_util.clamp(0.0, 100.0);
    let label = format!(
        "{:.1}% {}/{}",
        percent,
        format::format_bytes(total_used),
        format::format_bytes(total_mem),
    );

    let block = Block::bordered()
        .title(" ■ GPU ")
        .title_style(Style::default().fg(theme::ACCENT_MAUVE).add_modifier(Modifier::BOLD))
        .border_style(Style::default().fg(theme::ACCENT_MAUVE));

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
