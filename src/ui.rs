use crate::app::{ActivePane, App, FeedFilter, ModelHealth};
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Borders, Clear, List, ListItem, Paragraph, Wrap,
};
use ratatui::Frame;

const MIN_WIDTH: u16 = 38;
const MIN_HEIGHT: u16 = 14;
const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

#[derive(Clone, Copy)]
struct Theme {
    name: &'static str,
    accent: Color,
    border_active: Color,
    border_inactive: Color,
    label: Color,
    text: Color,
    muted: Color,
    ok: Color,
    warn: Color,
    err: Color,
    highlight_bg: Color,
}

fn theme_for(index: usize) -> Theme {
    match index % 3 {
        0 => Theme {
            name: "Midnight",
            accent: Color::Rgb(56, 189, 248),
            border_active: Color::Rgb(56, 189, 248),
            border_inactive: Color::Rgb(71, 85, 105),
            label: Color::Rgb(148, 163, 184),
            text: Color::Rgb(241, 245, 249),
            muted: Color::Rgb(100, 116, 139),
            ok: Color::Rgb(52, 211, 153),
            warn: Color::Rgb(251, 191, 36),
            err: Color::Rgb(248, 113, 113),
            highlight_bg: Color::Rgb(30, 41, 59),
        },
        1 => Theme {
            name: "Nord",
            accent: Color::Rgb(136, 192, 208),
            border_active: Color::Rgb(136, 192, 208),
            border_inactive: Color::Rgb(76, 86, 106),
            label: Color::Rgb(129, 161, 193),
            text: Color::Rgb(236, 239, 244),
            muted: Color::Rgb(100, 110, 130),
            ok: Color::Rgb(163, 190, 140),
            warn: Color::Rgb(235, 203, 139),
            err: Color::Rgb(191, 97, 106),
            highlight_bg: Color::Rgb(59, 66, 82),
        },
        _ => Theme {
            name: "Classic",
            accent: Color::White,
            border_active: Color::Yellow,
            border_inactive: Color::Gray,
            label: Color::Gray,
            text: Color::White,
            muted: Color::Gray,
            ok: Color::LightGreen,
            warn: Color::Yellow,
            err: Color::LightRed,
            highlight_bg: Color::DarkGray,
        },
    }
}

pub fn draw(f: &mut Frame, app: &App) {
    let area = f.area();
    let theme = theme_for(app.theme_index);

    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        let msg = Paragraph::new(vec![
            Line::from(Span::styled(
                "Terminal terlalu kecil",
                Style::default()
                    .fg(theme.warn)
                    .add_modifier(Modifier::BOLD),
            )),
            Line::from(format!(
                "Saat ini: {}x{}  |  Min: {}x{}",
                area.width, area.height, MIN_WIDTH, MIN_HEIGHT
            )),
        ])
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true })
        .block(
            Block::default()
                .title(" agy-top ")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.warn)),
        );
        f.render_widget(msg, area);
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(6),
            Constraint::Min(9),
            Constraint::Length(7),
            Constraint::Length(1),
        ])
        .split(area);

    draw_header(f, app, theme, chunks[0]);
    draw_middle(f, app, theme, chunks[1]);
    draw_feed(f, app, theme, chunks[2]);
    draw_footer(f, app, theme, chunks[3]);

    if app.show_help {
        draw_help_popup(f, theme, area);
    }
}

fn draw_header(f: &mut Frame, app: &App, theme: Theme, area: Rect) {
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

    let pulse = if app.feed_paused {
        "⏸"
    } else {
        SPINNER[app.spinner_tick % SPINNER.len()]
    };

    let header_lines = vec![
        Line::from(vec![
            Span::styled("Slot : ", Style::default().fg(theme.label)),
            Span::styled(
                slot_lbl,
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("  [{}]", theme.name),
                Style::default().fg(theme.muted),
            ),
        ]),
        Line::from(vec![
            Span::styled("Proj : ", Style::default().fg(theme.label)),
            Span::styled(
                format!("{} ({})", proj, akun),
                Style::default().fg(theme.text),
            ),
        ]),
        Line::from(vec![
            Span::styled("Mdl  : ", Style::default().fg(theme.label)),
            Span::styled(
                &app.current_model,
                Style::default().fg(theme.text).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("Reset: ", Style::default().fg(theme.label)),
            Span::styled(
                format!(
                    "{} ({})",
                    app.countdown_to_reset(),
                    app.reset_wib_label()
                ),
                Style::default().fg(theme.warn),
            ),
        ]),
    ];

    let header = Paragraph::new(header_lines).block(
        Block::default()
            .title(format!(
                " {} agy-top v{} | {} ",
                pulse,
                env!("CARGO_PKG_VERSION"),
                app.active_log_name
            ))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.accent)),
    );
    f.render_widget(header, area);
}

fn draw_middle(f: &mut Frame, app: &App, theme: Theme, area: Rect) {
    let mid_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(6)])
        .split(area);

    // Braille High-Res RPM Graph dengan gradasi warna
    let graph_width = mid_chunks[0].width.saturating_sub(2) as usize;
    let braille_line = render_braille_rpm(app, theme, graph_width);
    let rpm_block = Paragraph::new(braille_line).block(
        Block::default()
            .title(format!(" RPM (now: {}) ", app.current_minute_hits))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.border_inactive)),
    );
    f.render_widget(rpm_block, mid_chunks[0]);

    // Daftar Model Free Tier
    let models_focused = app.active_pane == ActivePane::Models;
    let border_color = if models_focused {
        theme.border_active
    } else {
        theme.border_inactive
    };

    let model_items: Vec<ListItem> = app
        .models
        .iter()
        .enumerate()
        .map(|(idx, m)| {
            let (badge, color) = match m.health {
                ModelHealth::Ready => ("READY", theme.ok),
                ModelHealth::HighDemand => ("503  ", theme.warn),
                ModelHealth::Exhausted => ("429  ", theme.err),
            };
            let req_text = match m.quota_limit {
                Some(limit) => format!("req:{}/{}", m.requests, limit),
                None => format!("req:{}", m.requests),
            };
            let gauge_text = match m.quota_limit {
                Some(limit) if limit > 0 => {
                    let ratio = (m.requests as f64 / limit as f64).clamp(0.0, 1.0);
                    let filled = (ratio * 6.0).round() as usize;
                    let empty = 6usize.saturating_sub(filled);
                    format!(" {}{}", "█".repeat(filled), "░".repeat(empty))
                }
                _ => String::new(),
            };
            let wait = m
                .remaining_block_secs()
                .map(|s| format!(" {}", format_duration(s)))
                .unwrap_or_default();

            let is_selected = models_focused && idx == app.selected_model;
            let row_style = if is_selected {
                Style::default().bg(theme.highlight_bg)
            } else {
                Style::default()
            };

            let line = Line::from(vec![
                Span::styled(
                    format!("[{}] ", badge),
                    Style::default().fg(color).add_modifier(Modifier::BOLD),
                ),
                Span::styled(format!("{:<10} ", m.name), Style::default().fg(theme.text)),
                Span::styled(req_text, Style::default().fg(theme.accent)),
                Span::styled(gauge_text, Style::default().fg(color)),
                Span::styled(wait, Style::default().fg(theme.warn)),
            ]);
            ListItem::new(line).style(row_style)
        })
        .collect();

    let model_list = List::new(model_items).block(
        Block::default()
            .title(" Free Tier Models ")
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(border_color)),
    );
    f.render_widget(model_list, mid_chunks[1]);
}

fn draw_feed(f: &mut Frame, app: &App, theme: Theme, area: Rect) {
    let feed_focused = app.active_pane == ActivePane::Feed;
    let border_color = if feed_focused {
        theme.border_active
    } else {
        theme.border_inactive
    };
    let status_lbl = if app.feed_paused { "PAUSED" } else { "LIVE" };
    let filter_lbl = match app.feed_filter {
        FeedFilter::All => "ALL",
        FeedFilter::Errors => "ERR",
        FeedFilter::Models => "MDL",
    };

    let visible = area.height.saturating_sub(2) as usize;
    let feed_items: Vec<ListItem> = app
        .events
        .iter()
        .rev()
        .filter(|e| match app.feed_filter {
            FeedFilter::All => true,
            FeedFilter::Errors => e.starts_with("[429]") || e.starts_with("[503]"),
            FeedFilter::Models => e.starts_with("[MDL]"),
        })
        .take(visible.max(1))
        .enumerate()
        .map(|(i, e)| {
            let fg = if e.starts_with("[429]") {
                theme.err
            } else if e.starts_with("[503]") {
                theme.warn
            } else if e.starts_with("[MDL]") {
                theme.accent
            } else if e.starts_with("[INF]") {
                if i == 0 {
                    theme.ok
                } else {
                    theme.muted
                }
            } else {
                theme.label
            };
            let style = if i == 0 {
                Style::default().fg(fg).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(fg)
            };
            ListItem::new(Line::from(Span::styled(e.as_str(), style)))
        })
        .collect();

    let feed = List::new(feed_items).block(
        Block::default()
            .title(format!(" Events [{} | {}] ", status_lbl, filter_lbl))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(border_color)),
    );
    f.render_widget(feed, area);
}

fn draw_footer(f: &mut Frame, _app: &App, theme: Theme, area: Rect) {
    let key_style = Style::default()
        .fg(theme.accent)
        .add_modifier(Modifier::BOLD);
    let txt_style = Style::default().fg(theme.muted);

    let line = Line::from(vec![
        Span::styled("q", key_style),
        Span::styled(":quit ", txt_style),
        Span::styled("r", key_style),
        Span::styled(":reset ", txt_style),
        Span::styled("t", key_style),
        Span::styled(":theme ", txt_style),
        Span::styled("f", key_style),
        Span::styled(":filter ", txt_style),
        Span::styled("spc", key_style),
        Span::styled(":pause ", txt_style),
        Span::styled("?", key_style),
        Span::styled(":help", txt_style),
    ]);
    f.render_widget(Paragraph::new(line).alignment(Alignment::Center), area);
}

fn draw_help_popup(f: &mut Frame, theme: Theme, area: Rect) {
    let popup = centered_rect(76, 65, area);
    f.render_widget(Clear, popup);

    let lines = vec![
        Line::from(vec![
            Span::styled("Q / Esc  ", Style::default().fg(theme.accent)),
            Span::raw("Keluar dari agy-top"),
        ]),
        Line::from(vec![
            Span::styled("R        ", Style::default().fg(theme.accent)),
            Span::raw("Reset hitungan & status lokal"),
        ]),
        Line::from(vec![
            Span::styled("1-5 / 0  ", Style::default().fg(theme.accent)),
            Span::raw("Intip slot agy1-5 / kembali Live"),
        ]),
        Line::from(vec![
            Span::styled("Tab      ", Style::default().fg(theme.accent)),
            Span::raw("Pindah fokus panel Models / Events"),
        ]),
        Line::from(vec![
            Span::styled("j / k ↑↓ ", Style::default().fg(theme.accent)),
            Span::raw("Pilih baris model"),
        ]),
        Line::from(vec![
            Span::styled("F        ", Style::default().fg(theme.accent)),
            Span::raw("Filter feed: ALL / ERR / MDL"),
        ]),
        Line::from(vec![
            Span::styled("Space    ", Style::default().fg(theme.accent)),
            Span::raw("Pause / Resume tampilan feed"),
        ]),
        Line::from(vec![
            Span::styled("T        ", Style::default().fg(theme.accent)),
            Span::raw("Ganti tema (Midnight/Nord/Classic)"),
        ]),
        Line::from(vec![
            Span::styled("?        ", Style::default().fg(theme.accent)),
            Span::raw("Tutup jendela bantuan ini"),
        ]),
    ];

    let block = Paragraph::new(lines)
        .wrap(Wrap { trim: true })
        .block(
            Block::default()
                .title(" Pintasan Keyboard ")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.accent)),
        );
    f.render_widget(block, popup);
}

fn render_braille_rpm(app: &App, theme: Theme, width: usize) -> Line<'static> {
    if width == 0 {
        return Line::from("");
    }
    let samples: Vec<u64> = app.rpm_history.iter().copied().collect();
    let max_val = samples.iter().copied().max().unwrap_or(1).max(1);
    let cols = width.min(samples.len() / 2 + samples.len() % 2);
    let start = samples.len().saturating_sub(cols * 2);
    let slice = &samples[start..];

    let mut spans = Vec::with_capacity(cols);
    for pair in slice.chunks(2) {
        let l = scale_level(pair[0], max_val);
        let r = pair
            .get(1)
            .map(|&v| scale_level(v, max_val))
            .unwrap_or(l);
        let ch = braille_char(l, r);
        let peak = l.max(r);
        let color = if peak >= 4 {
            theme.err
        } else if peak >= 2 {
            theme.warn
        } else {
            theme.ok
        };
        spans.push(Span::styled(ch.to_string(), Style::default().fg(color)));
    }
    Line::from(spans)
}

fn scale_level(val: u64, max_val: u64) -> u8 {
    if val == 0 {
        0
    } else {
        (((val as f64 / max_val as f64) * 4.0).ceil() as u8).clamp(1, 4)
    }
}

fn braille_char(left: u8, right: u8) -> char {
    let mut bits: u32 = 0;
    let l_bits = [0x40u32, 0x04, 0x02, 0x01];
    let r_bits = [0x80u32, 0x20, 0x10, 0x08];
    for i in 0..usize::from(left.min(4)) {
        bits |= l_bits[i];
    }
    for i in 0..usize::from(right.min(4)) {
        bits |= r_bits[i];
    }
    char::from_u32(0x2800 + bits).unwrap_or(' ')
}

fn format_duration(secs: u64) -> String {
    if secs >= 3600 {
        let h = secs / 3600;
        let m = (secs % 3600) / 60;
        let s = secs % 60;
        format!("{}h{:02}m{:02}s", h, m, s)
    } else if secs >= 60 {
        let m = secs / 60;
        let s = secs % 60;
        format!("{}m{:02}s", m, s)
    } else {
        format!("{}s", secs)
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1])[1]
}
