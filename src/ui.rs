use crate::app::{App, FeedFilter, ModelHealth, THEMES};
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Margin, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Borders, Clear, Gauge, List, ListItem, Paragraph, Scrollbar,
    ScrollbarOrientation, ScrollbarState, Wrap,
};
use ratatui::Frame;

const MIN_WIDTH: u16 = 38;
const MIN_HEIGHT: u16 = 14;
const MEDIUM_BREAKPOINT: u16 = 76;
const WIDE_BREAKPOINT: u16 = 110;
const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

#[derive(Clone, Copy)]
struct Theme {
    name: &'static str,
    bg: Color,
    surface: Color,
    overlay: Color,
    accent: Color,
    hydrogen: Color,
    alt_model: Color,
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

fn theme_for(index: usize, no_color: bool) -> Theme {
    if no_color {
        return Theme {
            name: "NoColor",
            bg: Color::Reset,
            surface: Color::Reset,
            overlay: Color::Reset,
            accent: Color::Reset,
            hydrogen: Color::Reset,
            alt_model: Color::Reset,
            border_active: Color::Reset,
            border_inactive: Color::Reset,
            label: Color::Reset,
            text: Color::Reset,
            muted: Color::Reset,
            ok: Color::Reset,
            warn: Color::Reset,
            err: Color::Reset,
            highlight_bg: Color::Reset,
        };
    }

    match index % THEMES.len() {
        0 => Theme {
            name: THEMES[0],
            bg: Color::Rgb(15, 23, 42),
            surface: Color::Rgb(21, 31, 52),
            overlay: Color::Rgb(27, 39, 64),
            accent: Color::Rgb(56, 189, 248),
            hydrogen: Color::Rgb(45, 212, 191),
            alt_model: Color::Rgb(192, 132, 252),
            border_active: Color::Rgb(56, 189, 248),
            border_inactive: Color::Rgb(63, 78, 102),
            label: Color::Rgb(148, 163, 184),
            text: Color::Rgb(241, 245, 249),
            muted: Color::Rgb(100, 116, 139),
            ok: Color::Rgb(52, 211, 153),
            warn: Color::Rgb(251, 191, 36),
            err: Color::Rgb(248, 113, 113),
            highlight_bg: Color::Rgb(39, 55, 84),
        },
        1 => Theme {
            name: THEMES[1],
            bg: Color::Rgb(241, 245, 249),
            surface: Color::Rgb(248, 250, 252),
            overlay: Color::Rgb(255, 255, 255),
            accent: Color::Rgb(2, 132, 199),
            hydrogen: Color::Rgb(13, 148, 136),
            alt_model: Color::Rgb(126, 34, 206),
            border_active: Color::Rgb(2, 132, 199),
            border_inactive: Color::Rgb(148, 163, 184),
            label: Color::Rgb(71, 85, 105),
            text: Color::Rgb(15, 23, 42),
            muted: Color::Rgb(100, 116, 139),
            ok: Color::Rgb(5, 150, 105),
            warn: Color::Rgb(180, 83, 9),
            err: Color::Rgb(220, 38, 38),
            highlight_bg: Color::Rgb(226, 232, 240),
        },
        2 => Theme {
            name: THEMES[2],
            bg: Color::Rgb(46, 52, 64),
            surface: Color::Rgb(53, 59, 73),
            overlay: Color::Rgb(59, 66, 82),
            accent: Color::Rgb(136, 192, 208),
            hydrogen: Color::Rgb(143, 188, 187),
            alt_model: Color::Rgb(180, 142, 173),
            border_active: Color::Rgb(136, 192, 208),
            border_inactive: Color::Rgb(76, 86, 106),
            label: Color::Rgb(166, 180, 200),
            text: Color::Rgb(236, 239, 244),
            muted: Color::Rgb(120, 132, 156),
            ok: Color::Rgb(163, 190, 140),
            warn: Color::Rgb(235, 203, 139),
            err: Color::Rgb(191, 97, 106),
            highlight_bg: Color::Rgb(67, 76, 94),
        },
        3 => Theme {
            name: THEMES[3],
            bg: Color::Rgb(40, 42, 54),
            surface: Color::Rgb(46, 49, 64),
            overlay: Color::Rgb(54, 57, 74),
            accent: Color::Rgb(139, 233, 253),
            hydrogen: Color::Rgb(80, 250, 123),
            alt_model: Color::Rgb(189, 147, 249),
            border_active: Color::Rgb(255, 121, 198),
            border_inactive: Color::Rgb(98, 114, 164),
            label: Color::Rgb(189, 147, 249),
            text: Color::Rgb(248, 248, 242),
            muted: Color::Rgb(118, 131, 175),
            ok: Color::Rgb(80, 250, 123),
            warn: Color::Rgb(241, 250, 140),
            err: Color::Rgb(255, 85, 85),
            highlight_bg: Color::Rgb(68, 71, 90),
        },
        4 => Theme {
            name: THEMES[4],
            bg: Color::Rgb(40, 40, 40),
            surface: Color::Rgb(48, 46, 44),
            overlay: Color::Rgb(60, 56, 54),
            accent: Color::Rgb(131, 165, 152),
            hydrogen: Color::Rgb(142, 192, 124),
            alt_model: Color::Rgb(211, 134, 155),
            border_active: Color::Rgb(250, 189, 47),
            border_inactive: Color::Rgb(102, 92, 84),
            label: Color::Rgb(168, 153, 132),
            text: Color::Rgb(235, 219, 178),
            muted: Color::Rgb(146, 131, 116),
            ok: Color::Rgb(184, 187, 38),
            warn: Color::Rgb(250, 189, 47),
            err: Color::Rgb(251, 73, 52),
            highlight_bg: Color::Rgb(80, 73, 69),
        },
        5 => Theme {
            name: THEMES[5],
            bg: Color::Rgb(26, 27, 38),
            surface: Color::Rgb(31, 35, 53),
            overlay: Color::Rgb(36, 40, 59),
            accent: Color::Rgb(122, 162, 247),
            hydrogen: Color::Rgb(42, 195, 222),
            alt_model: Color::Rgb(187, 154, 247),
            border_active: Color::Rgb(125, 207, 255),
            border_inactive: Color::Rgb(65, 72, 104),
            label: Color::Rgb(169, 177, 214),
            text: Color::Rgb(192, 202, 245),
            muted: Color::Rgb(86, 95, 137),
            ok: Color::Rgb(158, 206, 106),
            warn: Color::Rgb(224, 175, 104),
            err: Color::Rgb(247, 118, 142),
            highlight_bg: Color::Rgb(51, 59, 91),
        },
        6 => Theme {
            name: THEMES[6],
            bg: Color::Rgb(0, 0, 0),
            surface: Color::Rgb(12, 12, 12),
            overlay: Color::Rgb(24, 24, 24),
            accent: Color::Cyan,
            hydrogen: Color::LightCyan,
            alt_model: Color::LightMagenta,
            border_active: Color::Yellow,
            border_inactive: Color::Gray,
            label: Color::Gray,
            text: Color::White,
            muted: Color::DarkGray,
            ok: Color::LightGreen,
            warn: Color::Yellow,
            err: Color::LightRed,
            highlight_bg: Color::DarkGray,
        },
        // Auto (Transparent): dasar transparan, namun popup/overlay tetap solid agar teks tidak tembus
        _ => Theme {
            name: THEMES[7],
            bg: Color::Reset,
            surface: Color::Reset,
            overlay: Color::Rgb(20, 26, 38),
            accent: Color::Cyan,
            hydrogen: Color::Rgb(45, 212, 191),
            alt_model: Color::LightMagenta,
            border_active: Color::Cyan,
            border_inactive: Color::DarkGray,
            label: Color::Gray,
            text: Color::Reset,
            muted: Color::DarkGray,
            ok: Color::Green,
            warn: Color::Yellow,
            err: Color::Red,
            highlight_bg: Color::Rgb(38, 48, 66),
        },
    }
}

pub fn draw(f: &mut Frame, app: &App) {
    let area = f.area();
    let theme = theme_for(app.theme_index, app.no_color);

    f.render_widget(Block::default().style(Style::default().bg(theme.bg)), area);

    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        let msg = Paragraph::new(vec![
            Line::from(Span::styled(
                "Terminal terlalu kecil",
                Style::default().fg(theme.warn).add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(
                format!(
                    "Saat ini: {}x{}  |  Min: {}x{}",
                    area.width, area.height, MIN_WIDTH, MIN_HEIGHT
                ),
                Style::default().fg(theme.text),
            )),
        ])
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true })
        .block(
            Block::default()
                .title(" agy-top ")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.warn))
                .style(Style::default().bg(theme.surface)),
        );
        f.render_widget(msg, area);
        return;
    }

    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(10), Constraint::Length(1)])
        .split(area);

    let body = root[0];
    if body.width < MEDIUM_BREAKPOINT {
        draw_compact_layout(f, app, theme, body);
    } else if body.width < WIDE_BREAKPOINT {
        draw_two_column_layout(f, app, theme, body, 50, false);
    } else {
        draw_two_column_layout(f, app, theme, body, 56, true);
    }

    draw_footer(f, app, theme, root[1]);

    if app.show_help {
        draw_help_popup(f, theme, area);
    } else if app.show_theme_picker {
        draw_theme_popup(f, app, theme, area);
    } else if app.show_slot_picker {
        draw_slot_popup(f, app, theme, area);
    }
}

fn draw_compact_layout(f: &mut Frame, app: &App, theme: Theme, area: Rect) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(6),
            Constraint::Length(4),
            Constraint::Length(7),
            Constraint::Min(5),
        ])
        .split(area);

    draw_header(f, app, theme, rows[0]);
    draw_rpm(f, app, theme, rows[1]);
    draw_models(f, app, theme, rows[2]);
    draw_feed(f, app, theme, rows[3]);
}

fn draw_two_column_layout(
    f: &mut Frame,
    app: &App,
    theme: Theme,
    area: Rect,
    left_pct: u16,
    is_wide: bool,
) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(left_pct),
            Constraint::Percentage(100 - left_pct),
        ])
        .split(area);

    let left = cols[0];
    let right = cols[1];

    let rpm_height = if left.height >= 26 { 6 } else { 4 };
    let show_stats = left.height >= 23;
    let show_slots = left.height >= 30 && is_wide;

    let mut constraints = vec![
        Constraint::Length(7),          // Header + Gauge Reset Harian
        Constraint::Length(rpm_height), // RPM Braille Multi-Baris
        Constraint::Length(7),          // Free Tier Models Table
    ];
    if show_stats {
        constraints.push(Constraint::Length(6)); // Distribusi Model + Statistik Sesi
    }
    if show_slots {
        constraints.push(Constraint::Min(6)); // Slots Overview + Legend
    } else {
        constraints.push(Constraint::Min(5)); // Panduan Warna (ringkas, tidak meluber)
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(left);

    draw_header(f, app, theme, chunks[0]);
    draw_rpm(f, app, theme, chunks[1]);
    draw_models(f, app, theme, chunks[2]);

    let mut idx = 3;
    if show_stats {
        draw_stats_and_bars(f, app, theme, chunks[idx]);
        idx += 1;
    }

    if show_slots {
        let bottom = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(5), Constraint::Length(5)])
            .split(chunks[idx]);
        draw_slots_overview(f, app, theme, bottom[0]);
        draw_legend_card(f, theme, bottom[1]);
    } else {
        draw_legend_card(f, theme, chunks[idx]);
    }

    draw_feed(f, app, theme, right);
}

fn draw_header(f: &mut Frame, app: &App, theme: Theme, area: Rect) {
    let inner_w = area.width.saturating_sub(2) as usize;
    let (slot_lbl, proj, akun) = if let Some(sel) = app.inspected_slot {
        if let Some(s) = app.slots.get(&sel) {
            (
                format!("agy{} (intip)", sel),
                s.project.clone(),
                s.akun.clone(),
            )
        } else {
            (format!("agy{} (kosong)", sel), "-".into(), "-".into())
        }
    } else if let Some(sess) = &app.active_session {
        (
            format!("agy{} (aktif)", sess.slot),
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
    let pulse_color = if app.feed_paused {
        theme.warn
    } else if app.is_recently_active() {
        theme.ok
    } else {
        theme.accent
    };

    let title_prefix = format!(" {} agy-top v{} | ", pulse, env!("CARGO_PKG_VERSION"));
    let max_log_len = inner_w
        .saturating_sub(title_prefix.chars().count() + 1)
        .max(8);
    let log_short = truncate_chars(&app.active_log_name, max_log_len);

    let slot_meta = format!("{} ({} akun) | {}", slot_lbl, app.slots.len(), theme.name);
    let slot_short = truncate_chars(&slot_meta, inner_w.saturating_sub(8));
    let proj_short = truncate_chars(&format!("{} ({})", proj, akun), inner_w.saturating_sub(8));
    let req_suffix = format!(" | Req: {}", app.total_requests());
    let max_model_len = inner_w
        .saturating_sub(8 + req_suffix.chars().count())
        .max(8);
    let model_short = truncate_chars(&app.current_model, max_model_len);

    let mut model_spans = vec![Span::styled("Model : ", Style::default().fg(theme.label))];
    model_spans.extend(styled_model_label(&model_short, theme, true));
    model_spans.push(Span::styled(" | Req: ", Style::default().fg(theme.label)));
    model_spans.push(Span::styled(
        app.total_requests().to_string(),
        Style::default()
            .fg(theme.accent)
            .add_modifier(Modifier::BOLD),
    ));

    let block = Block::default()
        .title(Line::from(vec![
            Span::styled(format!(" {} ", pulse), Style::default().fg(pulse_color)),
            Span::styled(
                format!("agy-top v{} | {} ", env!("CARGO_PKG_VERSION"), log_short),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
        ]))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.border_active))
        .style(Style::default().bg(theme.surface));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let show_gauge = inner.height >= 5;
    let rows = if show_gauge {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(4), Constraint::Length(1)])
            .split(inner)
    } else {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(1)])
            .split(inner)
    };

    let header_lines = vec![
        Line::from(vec![
            Span::styled("Slot  : ", Style::default().fg(theme.label)),
            Span::styled(
                slot_short,
                Style::default().fg(theme.text).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("Proj  : ", Style::default().fg(theme.label)),
            Span::styled(proj_short, Style::default().fg(theme.text)),
        ]),
        Line::from(model_spans),
        Line::from(vec![
            Span::styled("Reset : ", Style::default().fg(theme.label)),
            Span::styled(
                format!("{} ({})", app.countdown_to_reset(), app.reset_wib_label()),
                Style::default().fg(theme.warn),
            ),
        ]),
    ];
    f.render_widget(Paragraph::new(header_lines), rows[0]);

    if show_gauge {
        let pct = (app.reset_progress() * 100.0).round() as u16;
        let gauge = Gauge::default()
            .ratio(app.reset_progress())
            .label(format!("siklus reset {}%", pct))
            .gauge_style(Style::default().fg(theme.accent).bg(theme.highlight_bg));
        f.render_widget(gauge, rows[1]);
    }
}

fn draw_rpm(f: &mut Frame, app: &App, theme: Theme, area: Rect) {
    let max_val = app
        .rpm_history
        .iter()
        .copied()
        .chain(std::iter::once(app.current_minute_hits))
        .max()
        .unwrap_or(0);

    let block = Block::default()
        .title(format!(
            " RPM (menit ini: {} | peak: {}) ",
            app.current_minute_hits, max_val
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.border_inactive))
        .style(Style::default().bg(theme.surface));

    let inner = block.inner(area);
    f.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let lines = render_braille_rpm(app, theme, inner.width as usize, inner.height as usize);
    f.render_widget(Paragraph::new(lines), inner);
}

fn draw_models(f: &mut Frame, app: &App, theme: Theme, area: Rect) {
    let inner_w = area.width.saturating_sub(2) as usize;
    let compact = inner_w < 44;

    let mut items = Vec::with_capacity(app.models.len() + 1);
    let header_text = if compact {
        format!("{:<6} {:<10} {:>4} {:>5}", "ST", "MODEL", "REQ", "WAIT")
    } else {
        format!("{:<8} {:<11} {:<9} {}", "STATUS", "MODEL", "REQ", "WAIT")
    };
    items.push(ListItem::new(Line::from(Span::styled(
        header_text,
        Style::default()
            .fg(theme.muted)
            .add_modifier(Modifier::BOLD),
    ))));

    for m in &app.models {
        let (sym, badge, status_color) = match m.health {
            ModelHealth::Idle => ("○", "IDLE", theme.muted),
            ModelHealth::Ok => ("●", "OK  ", theme.ok),
            ModelHealth::HighDemand => ("▲", "503 ", theme.warn),
            ModelHealth::Exhausted => ("■", "429 ", theme.err),
        };
        let model_color = model_family_color(m.name, theme);
        let req_text = match m.quota_limit {
            Some(limit) => format!("{}/{}", m.requests, limit),
            None => format!("{}", m.requests),
        };
        let wait_opt = m.remaining_block_secs();
        let wait_text = wait_opt
            .map(format_duration)
            .unwrap_or_else(|| "-".to_string());
        let wait_color = if wait_opt.is_some() {
            if m.health == ModelHealth::Exhausted {
                theme.err
            } else {
                theme.warn
            }
        } else {
            theme.muted
        };

        let line = if compact {
            Line::from(vec![
                Span::styled(
                    format!("{sym} {:<4} ", badge.trim()),
                    Style::default()
                        .fg(status_color)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("{:<10} ", truncate_chars(m.name, 10)),
                    Style::default().fg(model_color),
                ),
                Span::styled(
                    format!("{:>4} ", req_text),
                    Style::default().fg(theme.accent),
                ),
                Span::styled(format!("{:>5}", wait_text), Style::default().fg(wait_color)),
            ])
        } else {
            Line::from(vec![
                Span::styled(
                    format!("{sym} {badge}  "),
                    Style::default()
                        .fg(status_color)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(format!("{:<11} ", m.name), Style::default().fg(model_color)),
                Span::styled(
                    format!("{:<9} ", req_text),
                    Style::default().fg(theme.accent),
                ),
                Span::styled(wait_text, Style::default().fg(wait_color)),
            ])
        };
        items.push(ListItem::new(line).style(Style::default().bg(theme.surface)));
    }

    let model_list = List::new(items).block(
        Block::default()
            .title(" Free Tier Models ")
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.border_inactive))
            .style(Style::default().bg(theme.surface)),
    );
    f.render_widget(model_list, area);
}

fn draw_stats_and_bars(f: &mut Frame, app: &App, theme: Theme, area: Rect) {
    let block = Block::default()
        .title(format!(
            " Distribusi & Statistik (uptime {}) ",
            app.uptime_label()
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.border_inactive))
        .style(Style::default().bg(theme.surface));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let total = app.total_requests();
    let max_bar = inner.width.saturating_sub(22).clamp(6, 28) as usize;
    let mut lines = Vec::new();

    for m in &app.models {
        let ratio = if total > 0 {
            m.requests as f64 / total as f64
        } else {
            0.0
        };
        let filled = (ratio * max_bar as f64).round() as usize;
        let empty = max_bar.saturating_sub(filled);
        let pct = (ratio * 100.0).round() as u16;
        let m_color = model_family_color(m.name, theme);
        lines.push(Line::from(vec![
            Span::styled(format!("{:<11} ", m.name), Style::default().fg(theme.text)),
            Span::styled("█".repeat(filled), Style::default().fg(m_color)),
            Span::styled("░".repeat(empty), Style::default().fg(theme.muted)),
            Span::styled(format!(" {:>3}%", pct), Style::default().fg(theme.label)),
        ]));
    }

    if inner.height >= 5 {
        lines.push(Line::from(vec![
            Span::styled("REQ:", Style::default().fg(theme.label)),
            Span::styled(
                format!("{}  ", total),
                Style::default().fg(theme.ok).add_modifier(Modifier::BOLD),
            ),
            Span::styled("MDL:", Style::default().fg(theme.label)),
            Span::styled(
                format!("{}  ", app.count_mdl),
                Style::default().fg(theme.accent),
            ),
            Span::styled("503:", Style::default().fg(theme.label)),
            Span::styled(
                format!("{}  ", app.count_503),
                Style::default().fg(theme.warn),
            ),
            Span::styled("429:", Style::default().fg(theme.label)),
            Span::styled(format!("{}", app.count_429), Style::default().fg(theme.err)),
        ]));
    }
    f.render_widget(Paragraph::new(lines), inner);
}

fn draw_slots_overview(f: &mut Frame, app: &App, theme: Theme, area: Rect) {
    let active_slot = app
        .inspected_slot
        .or_else(|| app.active_session.as_ref().map(|s| s.slot));
    let inner_w = area.width.saturating_sub(4) as usize;
    let mut items = Vec::new();

    if app.slots.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "Belum ada slot terdaftar (jalankan agy-set 1)",
            Style::default().fg(theme.muted),
        ))));
    } else {
        for (&k, s) in &app.slots {
            let is_active = active_slot == Some(k);
            let marker = if is_active { "●" } else { "○" };
            let m_color = if is_active { theme.ok } else { theme.muted };
            let label = truncate_chars(
                &format!("agy{:<2} {} ({})", k, s.project, s.akun),
                inner_w.saturating_sub(3),
            );
            let style = if is_active {
                Style::default()
                    .bg(theme.highlight_bg)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().bg(theme.surface)
            };
            items.push(
                ListItem::new(Line::from(vec![
                    Span::styled(format!("{marker} "), Style::default().fg(m_color)),
                    Span::styled(label, Style::default().fg(theme.text)),
                ]))
                .style(style),
            );
        }
    }

    let list = List::new(items).block(
        Block::default()
            .title(format!(" Slots ({}) [tekan s] ", app.slots.len()))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.border_inactive))
            .style(Style::default().bg(theme.surface)),
    );
    f.render_widget(list, area);
}

fn draw_legend_card(f: &mut Frame, theme: Theme, area: Rect) {
    if area.height < 4 {
        return;
    }
    let compact = area.width < 46;
    let lines = if compact {
        vec![
            Line::from(vec![
                Span::styled("○ ", Style::default().fg(theme.muted)),
                Span::styled("IDLE ", Style::default().fg(theme.text)),
                Span::styled("● ", Style::default().fg(theme.ok)),
                Span::styled("OK ", Style::default().fg(theme.text)),
                Span::styled("▲ ", Style::default().fg(theme.warn)),
                Span::styled("503 ", Style::default().fg(theme.text)),
                Span::styled("■ ", Style::default().fg(theme.err)),
                Span::styled("429", Style::default().fg(theme.text)),
            ]),
            Line::from(vec![
                Span::styled("Hydrogen ", Style::default().fg(theme.hydrogen)),
                Span::styled("Flash ", Style::default().fg(theme.accent)),
                Span::styled("Neon", Style::default().fg(theme.alt_model)),
            ]),
            Line::from(vec![
                Span::styled("Low ", Style::default().fg(theme.ok)),
                Span::styled("Med ", Style::default().fg(theme.accent)),
                Span::styled("High ", Style::default().fg(theme.warn)),
                Span::styled("XHigh", Style::default().fg(theme.err)),
            ]),
        ]
    } else {
        vec![
            Line::from(vec![
                Span::styled("Status  : ", Style::default().fg(theme.label)),
                Span::styled("○ IDLE  ", Style::default().fg(theme.muted)),
                Span::styled("● OK  ", Style::default().fg(theme.ok)),
                Span::styled("▲ 503  ", Style::default().fg(theme.warn)),
                Span::styled("■ 429", Style::default().fg(theme.err)),
            ]),
            Line::from(vec![
                Span::styled("Model   : ", Style::default().fg(theme.label)),
                Span::styled("Hydrogen  ", Style::default().fg(theme.hydrogen)),
                Span::styled("Flash  ", Style::default().fg(theme.accent)),
                Span::styled("Neon/Lainnya", Style::default().fg(theme.alt_model)),
            ]),
            Line::from(vec![
                Span::styled("Thinking: ", Style::default().fg(theme.label)),
                Span::styled("Low  ", Style::default().fg(theme.ok)),
                Span::styled("Medium  ", Style::default().fg(theme.accent)),
                Span::styled("High  ", Style::default().fg(theme.warn)),
                Span::styled("XHigh", Style::default().fg(theme.err)),
            ]),
        ]
    };

    let card = Paragraph::new(lines).block(
        Block::default()
            .title(" Panduan Warna ")
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.border_inactive))
            .style(Style::default().bg(theme.surface)),
    );
    f.render_widget(card, area);
}

fn draw_feed(f: &mut Frame, app: &App, theme: Theme, area: Rect) {
    let pulse_dot = if app.feed_paused {
        "⏸ PAUSED"
    } else if app.spinner_tick % 2 == 0 {
        "● LIVE"
    } else {
        "○ LIVE"
    };
    let dot_color = if app.feed_paused {
        theme.warn
    } else if app.is_recently_active() {
        theme.ok
    } else {
        theme.accent
    };
    let filter_lbl = match app.feed_filter {
        FeedFilter::All => "ALL",
        FeedFilter::Errors => "ERROR",
        FeedFilter::Models => "MODEL",
    };

    let filtered = app.filtered_events();
    let total = filtered.len();
    let visible = area.height.saturating_sub(2) as usize;
    let inner_w = area.width.saturating_sub(2) as usize;
    let skip = app.feed_scroll.min(total.saturating_sub(1));

    let mut feed_items: Vec<ListItem> = filtered
        .into_iter()
        .skip(skip)
        .take(visible.max(1))
        .enumerate()
        .map(|(i, e)| {
            let is_newest = skip == 0 && i == 0;
            let count_suffix = if e.count > 1 {
                format!("  (×{})", e.count)
            } else {
                String::new()
            };
            let max_text = inner_w.saturating_sub(e.tag.len() + count_suffix.chars().count() + 2);
            let body = truncate_chars(&e.text, max_text.max(8));

            let tag_color = match e.tag {
                "[429]" => theme.err,
                "[503]" => theme.warn,
                "[MDL]" => theme.accent,
                "[INF]" => theme.ok,
                "[END]" => theme.muted,
                _ => theme.label,
            };

            let mut spans = vec![Span::styled(
                format!("{} ", e.tag),
                Style::default()
                    .fg(tag_color)
                    .add_modifier(if is_newest || e.tag == "[429]" {
                        Modifier::BOLD
                    } else {
                        Modifier::empty()
                    }),
            )];

            if e.tag == "[MDL]" {
                spans.extend(styled_model_label(&body, theme, is_newest));
            } else {
                let text_color = if e.tag == "[END]" {
                    theme.muted
                } else if e.tag == "[429]" {
                    theme.err
                } else if e.tag == "[503]" {
                    theme.warn
                } else {
                    theme.text
                };
                spans.push(Span::styled(body, Style::default().fg(text_color)));
            }

            if !count_suffix.is_empty() {
                spans.push(Span::styled(
                    count_suffix,
                    Style::default()
                        .fg(theme.muted)
                        .add_modifier(Modifier::BOLD),
                ));
            }

            ListItem::new(Line::from(spans)).style(Style::default().bg(theme.surface))
        })
        .collect();

    if feed_items.is_empty() {
        feed_items.push(ListItem::new(Line::from(Span::styled(
            "Belum ada aktivitas log pada filter ini.",
            Style::default().fg(theme.muted).bg(theme.surface),
        ))));
    }

    let scroll_tag = if skip > 0 {
        format!(" | ↑+{skip}")
    } else {
        String::new()
    };

    let title = Line::from(vec![
        Span::styled(
            format!(" {pulse_dot} "),
            Style::default().fg(dot_color).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("Events | {filter_lbl} ({total} unik{scroll_tag}) "),
            Style::default().fg(theme.accent),
        ),
    ]);

    let feed = List::new(feed_items).block(
        Block::default()
            .title(title)
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.border_active))
            .style(Style::default().bg(theme.surface)),
    );
    f.render_widget(feed, area);

    if total > visible {
        let mut state = ScrollbarState::new(total).position(skip);
        let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
            .begin_symbol(None)
            .end_symbol(None)
            .style(Style::default().fg(theme.muted));
        f.render_stateful_widget(
            scrollbar,
            area.inner(Margin {
                vertical: 1,
                horizontal: 0,
            }),
            &mut state,
        );
    }
}

fn draw_footer(f: &mut Frame, app: &App, theme: Theme, area: Rect) {
    let k = Style::default()
        .fg(theme.accent)
        .bg(theme.bg)
        .add_modifier(Modifier::BOLD);
    let t = Style::default().fg(theme.muted).bg(theme.bg);

    let line = if app.show_theme_picker {
        Line::from(vec![
            Span::styled("↑↓", k),
            Span::styled(":preview ", t),
            Span::styled("Enter", k),
            Span::styled(":simpan ", t),
            Span::styled("Esc", k),
            Span::styled(":batal", t),
        ])
    } else if app.show_slot_picker {
        Line::from(vec![
            Span::styled("ketik", k),
            Span::styled(":cari ", t),
            Span::styled("↑↓", k),
            Span::styled(":pilih ", t),
            Span::styled("Enter", k),
            Span::styled(":intip ", t),
            Span::styled("Esc", k),
            Span::styled(":tutup", t),
        ])
    } else if app.show_help {
        Line::from(vec![
            Span::styled("Esc / ?", k),
            Span::styled(":tutup bantuan", t),
        ])
    } else if area.width < 60 {
        Line::from(vec![
            Span::styled("q", k),
            Span::styled(":keluar ", t),
            Span::styled("s", k),
            Span::styled(":slot ", t),
            Span::styled("t", k),
            Span::styled(":tema ", t),
            Span::styled("f", k),
            Span::styled(":filter ", t),
            Span::styled("?", k),
            Span::styled(":bantuan", t),
        ])
    } else {
        Line::from(vec![
            Span::styled("q", k),
            Span::styled(":keluar  ", t),
            Span::styled("s", k),
            Span::styled(":slot  ", t),
            Span::styled("t", k),
            Span::styled(":tema  ", t),
            Span::styled("f", k),
            Span::styled(":filter  ", t),
            Span::styled("space", k),
            Span::styled(":pause  ", t),
            Span::styled("↑↓/scroll", k),
            Span::styled(":geser  ", t),
            Span::styled("?", k),
            Span::styled(":bantuan", t),
        ])
    };

    f.render_widget(
        Paragraph::new(line)
            .style(Style::default().bg(theme.bg))
            .alignment(Alignment::Center),
        area,
    );
}

fn draw_theme_popup(f: &mut Frame, app: &App, theme: Theme, area: Rect) {
    let popup = centered_rect(56, 62, area);
    f.render_widget(Clear, popup);

    let items: Vec<ListItem> = THEMES
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let selected = i == app.theme_cursor;
            let prefix = if selected { "▸ " } else { "  " };
            let style = if selected {
                Style::default()
                    .fg(theme.accent)
                    .bg(theme.highlight_bg)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme.text).bg(theme.overlay)
            };
            ListItem::new(Line::from(format!("{prefix}{name}"))).style(style)
        })
        .collect();

    let list = List::new(items).block(
        Block::default()
            .title(" Pilih Tema (otomatis tersimpan) ")
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.accent))
            .style(Style::default().bg(theme.overlay)),
    );
    f.render_widget(list, popup);
}

fn draw_slot_popup(f: &mut Frame, app: &App, theme: Theme, area: Rect) {
    let popup = centered_rect(74, 70, area);
    f.render_widget(Clear, popup);

    let block = Block::default()
        .title(format!(" Daftar Akun/Slot ({} slot) ", app.slots.len()))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.accent))
        .style(Style::default().bg(theme.overlay));
    let inner = block.inner(popup);
    f.render_widget(block, popup);

    let sections = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(1)])
        .split(inner);

    let search_line = if app.slot_query.is_empty() {
        Line::from(vec![
            Span::styled("Cari: ", Style::default().fg(theme.accent)),
            Span::styled(
                "(ketik nama project atau email...)",
                Style::default().fg(theme.muted),
            ),
        ])
    } else {
        Line::from(vec![
            Span::styled("Cari: ", Style::default().fg(theme.accent)),
            Span::styled(
                app.slot_query.as_str(),
                Style::default().fg(theme.text).add_modifier(Modifier::BOLD),
            ),
        ])
    };
    f.render_widget(
        Paragraph::new(search_line).style(Style::default().bg(theme.highlight_bg)),
        sections[0],
    );

    let all_rows = app.filtered_slot_rows();
    let total = all_rows.len();
    let visible = sections[1].height as usize;
    let start = if app.slot_cursor >= visible && visible > 0 {
        app.slot_cursor + 1 - visible
    } else {
        0
    };

    let items: Vec<ListItem> = all_rows
        .iter()
        .enumerate()
        .skip(start)
        .take(visible.max(1))
        .map(|(i, (label, slot_opt))| {
            let selected = i == app.slot_cursor;
            let is_active = *slot_opt == app.inspected_slot;
            let prefix = if selected { "▸ " } else { "  " };
            let suffix = if is_active { " *" } else { "" };
            let style = if selected {
                Style::default()
                    .fg(theme.accent)
                    .bg(theme.highlight_bg)
                    .add_modifier(Modifier::BOLD)
            } else if is_active {
                Style::default().fg(theme.ok).bg(theme.overlay)
            } else {
                Style::default().fg(theme.text).bg(theme.overlay)
            };
            ListItem::new(Line::from(format!("{prefix}{label}{suffix}"))).style(style)
        })
        .collect();

    f.render_widget(
        List::new(items).style(Style::default().bg(theme.overlay)),
        sections[1],
    );

    if total > visible {
        let mut state = ScrollbarState::new(total).position(app.slot_cursor);
        let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
            .begin_symbol(None)
            .end_symbol(None)
            .style(Style::default().fg(theme.muted));
        f.render_stateful_widget(scrollbar, sections[1], &mut state);
    }
}

fn draw_help_popup(f: &mut Frame, theme: Theme, area: Rect) {
    let popup = centered_rect(76, 72, area);
    f.render_widget(Clear, popup);

    let k = Style::default()
        .fg(theme.accent)
        .add_modifier(Modifier::BOLD);
    let t = Style::default().fg(theme.text);

    let lines = vec![
        Line::from(vec![
            Span::styled("Q / Esc    ", k),
            Span::styled("Keluar / tutup popup", t),
        ]),
        Line::from(vec![
            Span::styled("1-9 / 0    ", k),
            Span::styled("Intip cepat slot agy1-9 / kembali Live", t),
        ]),
        Line::from(vec![
            Span::styled("S          ", k),
            Span::styled("Daftar semua akun/slot + pencarian", t),
        ]),
        Line::from(vec![
            Span::styled("↑/↓ j/k    ", k),
            Span::styled("Scroll Events (↑ terbaru, ↓ lama)", t),
        ]),
        Line::from(vec![
            Span::styled("Roda Mouse ", k),
            Span::styled("Atas = terbaru, Bawah = log lama", t),
        ]),
        Line::from(vec![
            Span::styled("Home / End ", k),
            Span::styled("Lompat ke event terbaru / terlama (g / G)", t),
        ]),
        Line::from(vec![
            Span::styled("F          ", k),
            Span::styled("Filter feed: ALL / ERROR / MODEL", t),
        ]),
        Line::from(vec![
            Span::styled("Space      ", k),
            Span::styled("Jeda / lanjutkan status LIVE/PAUSED", t),
        ]),
        Line::from(vec![
            Span::styled("T          ", k),
            Span::styled("Pilih tema (8 tema + tersimpan otomatis)", t),
        ]),
        Line::from(vec![
            Span::styled("R          ", k),
            Span::styled("Reset hitungan & status lokal", t),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Status  : ", Style::default().fg(theme.label)),
            Span::styled("○ IDLE  ", Style::default().fg(theme.muted)),
            Span::styled("● OK  ", Style::default().fg(theme.ok)),
            Span::styled("▲ 503  ", Style::default().fg(theme.warn)),
            Span::styled("■ 429", Style::default().fg(theme.err)),
        ]),
        Line::from(vec![
            Span::styled("Thinking: ", Style::default().fg(theme.label)),
            Span::styled("Low  ", Style::default().fg(theme.ok)),
            Span::styled("Medium  ", Style::default().fg(theme.accent)),
            Span::styled("High  ", Style::default().fg(theme.warn)),
            Span::styled("XHigh", Style::default().fg(theme.err)),
        ]),
    ];

    let block = Paragraph::new(lines).wrap(Wrap { trim: true }).block(
        Block::default()
            .title(" Pintasan Keyboard & Warna ")
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.accent))
            .style(Style::default().bg(theme.overlay)),
    );
    f.render_widget(block, popup);
}

fn model_family_color(label: &str, theme: Theme) -> Color {
    let lower = label.to_lowercase();
    if lower.contains("hydrogen") {
        theme.hydrogen
    } else if lower.contains("flash") {
        theme.accent
    } else if lower.contains("neon")
        || lower.contains("helium")
        || lower.contains("carbon")
        || lower.contains("argon")
    {
        theme.alt_model
    } else {
        theme.text
    }
}

fn thinking_level_color(tier: &str, theme: Theme) -> Color {
    let lower = tier.to_lowercase();
    if lower.contains("xhigh") {
        theme.err
    } else if lower.contains("high") {
        theme.warn
    } else if lower.contains("medium") {
        theme.accent
    } else if lower.contains("low") {
        theme.ok
    } else {
        theme.muted
    }
}

fn styled_model_label(label: &str, theme: Theme, bold_base: bool) -> Vec<Span<'static>> {
    let base_color = model_family_color(label, theme);
    let base_style = if bold_base {
        Style::default().fg(base_color).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(base_color)
    };

    if let (Some(open), Some(close)) = (label.rfind('('), label.rfind(')')) {
        if close > open {
            let name = label[..open].to_string();
            let tier = label[open..=close].to_string();
            let tier_color = thinking_level_color(&tier, theme);
            return vec![
                Span::styled(name, base_style),
                Span::styled(
                    tier,
                    Style::default().fg(tier_color).add_modifier(Modifier::BOLD),
                ),
            ];
        }
    }

    vec![Span::styled(label.to_string(), base_style)]
}

fn render_braille_rpm(app: &App, theme: Theme, width: usize, height: usize) -> Vec<Line<'static>> {
    let samples: Vec<u64> = app
        .rpm_history
        .iter()
        .copied()
        .chain(std::iter::once(app.current_minute_hits))
        .collect();
    let max_val = samples.iter().copied().max().unwrap_or(0);
    if max_val == 0 {
        let mut lines = Vec::with_capacity(height);
        for row_idx in 0..height {
            let ch = if row_idx + 1 == height { "⣀" } else { " " };
            lines.push(Line::from(Span::styled(
                ch.repeat(width),
                Style::default().fg(theme.muted),
            )));
        }
        return lines;
    }

    let scale_max = max_val.max(1);
    let cols = width.min(samples.len() / 2 + samples.len() % 2).max(1);
    let start = samples.len().saturating_sub(cols * 2);
    let slice = &samples[start..];
    let total_dots = height * 4;
    let mut lines = Vec::with_capacity(height);

    for row_idx in 0..height {
        let row_from_bottom = height - 1 - row_idx;
        let base_dot = row_from_bottom * 4;
        let mut spans = Vec::with_capacity(cols);

        for pair in slice.chunks(2) {
            let lv = (((pair[0] as f64 / scale_max as f64) * total_dots as f64).ceil() as usize)
                .min(total_dots);
            let rv = pair
                .get(1)
                .map(|&v| {
                    (((v as f64 / scale_max as f64) * total_dots as f64).ceil() as usize)
                        .min(total_dots)
                })
                .unwrap_or(lv);

            let l_in_row = lv.saturating_sub(base_dot).min(4) as u8;
            let r_in_row = rv.saturating_sub(base_dot).min(4) as u8;
            let ch = if l_in_row == 0 && r_in_row == 0 {
                if row_from_bottom == 0 {
                    '⣀'
                } else {
                    ' '
                }
            } else {
                braille_char(l_in_row, r_in_row)
            };

            let peak_ratio = lv.max(rv) as f64 / total_dots.max(1) as f64;
            let color = if l_in_row == 0 && r_in_row == 0 {
                theme.muted
            } else if peak_ratio >= 0.75 {
                theme.err
            } else if peak_ratio >= 0.45 {
                theme.warn
            } else {
                theme.ok
            };
            spans.push(Span::styled(ch.to_string(), Style::default().fg(color)));
        }
        lines.push(Line::from(spans));
    }
    lines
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

fn truncate_chars(s: &str, max: usize) -> String {
    if max == 0 {
        return String::new();
    }
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let cut: String = s.chars().take(max.saturating_sub(1)).collect();
        format!("{}…", cut)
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
