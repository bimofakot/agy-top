use crate::app::{App, ModelHealth};
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Sparkline};
use ratatui::Frame;

pub fn draw(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(6),
            Constraint::Min(8),
            Constraint::Length(7),
        ])
        .split(f.area());

    // Panel Atas: Sesi Aktif & Countdown Reset
    let (slot_lbl, proj, akun) = if let Some(sel) = app.inspected_slot {
        if let Some(s) = app.slots.get(&sel) {
            (
                format!("agy{} (peek)", sel),
                s.project.clone(),
                s.akun.clone(),
            )
        } else {
            (format!("agy{} (empty)", sel), "-".into(), "-".into())
        }
    } else if let Some(sess) = &app.active_session {
        (
            format!("agy{} (active)", sess.slot),
            sess.project.clone(),
            sess.akun.clone(),
        )
    } else {
        ("idle".into(), "-".into(), "-".into())
    };

    let header_lines = vec![
        Line::from(vec![
            Span::styled("Slot : ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                slot_lbl,
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("Proj : ", Style::default().fg(Color::DarkGray)),
            Span::raw(format!("{} ({})", proj, akun)),
        ]),
        Line::from(vec![
            Span::styled("Mdl  : ", Style::default().fg(Color::DarkGray)),
            Span::styled(&app.current_model, Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled("Reset: ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{} (15:00 WIB)", app.countdown_to_reset()),
                Style::default().fg(Color::Yellow),
            ),
        ]),
    ];

    let header = Paragraph::new(header_lines).block(
        Block::default()
            .title(format!(" agy-top v0.0.1 | {} ", app.active_log_name))
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan)),
    );
    f.render_widget(header, chunks[0]);

    // Panel Tengah: Sparkline RPM + Status Model Free Tier
    let mid_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(4)])
        .split(chunks[1]);

    let spark_data: Vec<u64> = app.rpm_history.iter().copied().collect();
    let sparkline = Sparkline::default()
        .block(
            Block::default()
                .title(format!(" RPM (now: {}) ", app.current_minute_hits))
                .borders(Borders::ALL),
        )
        .data(&spark_data)
        .style(Style::default().fg(Color::Green));
    f.render_widget(sparkline, mid_chunks[0]);

    let model_items: Vec<ListItem> = app
        .models
        .iter()
        .map(|m| {
            let (badge, color) = match m.health {
                ModelHealth::Ready => ("READY", Color::Green),
                ModelHealth::HighDemand => ("503  ", Color::Yellow),
                ModelHealth::Exhausted => ("429  ", Color::Red),
            };
            let wait = m
                .remaining_block_secs()
                .map(|s| format!(" {}s", s))
                .unwrap_or_default();
            let line = Line::from(vec![
                Span::styled(format!("[{}] ", badge), Style::default().fg(color)),
                Span::raw(format!("{:<10} req:{}", m.name, m.requests)),
                Span::styled(wait, Style::default().fg(Color::DarkGray)),
            ]);
            ListItem::new(line)
        })
        .collect();

    let model_list = List::new(model_items).block(
        Block::default()
            .title(" Free Tier Models ")
            .borders(Borders::ALL),
    );
    f.render_widget(model_list, mid_chunks[1]);

    // Panel Bawah: Event Feed & Keybind
    let feed_items: Vec<ListItem> = app
        .events
        .iter()
        .rev()
        .take(4)
        .map(|e| ListItem::new(Line::from(e.as_str())))
        .collect();

    let feed = List::new(feed_items).block(
        Block::default()
            .title(" [Q] Quit  [R] Reset  [1-5] Peek  [0] Live ")
            .borders(Borders::ALL),
    );
    f.render_widget(feed, chunks[2]);
}
