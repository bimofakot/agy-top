mod app;
mod config;
mod ui;
mod watcher;

use app::App;
use crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, MouseEventKind,
};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io;
use std::time::{Duration, Instant};

fn restore_terminal() {
    let _ = disable_raw_mode();
    let _ = execute!(io::stdout(), LeaveAlternateScreen, DisableMouseCapture);
}

fn main() -> io::Result<()> {
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore_terminal();
        original_hook(info);
    }));

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();
    let log_rx = watcher::start_watcher();
    let mut last_cfg_refresh = Instant::now();

    while !app.should_quit {
        while let Ok(update) = log_rx.try_recv() {
            app.active_log_name = update.file_name;
            for ev in update.events {
                app.handle_log_event(ev);
            }
        }

        if last_cfg_refresh.elapsed() >= Duration::from_secs(2) {
            app.reload_config();
            last_cfg_refresh = Instant::now();
        }
        app.tick();

        terminal.draw(|f| ui::draw(f, &app))?;

        if event::poll(Duration::from_millis(250))? {
            match event::read()? {
                Event::Mouse(mouse) => match mouse.kind {
                    MouseEventKind::ScrollUp => {
                        if app.show_theme_picker {
                            app.theme_cursor_prev();
                        } else if app.show_slot_picker {
                            app.slot_cursor_prev();
                        } else {
                            app.scroll_feed_up(3);
                        }
                    }
                    MouseEventKind::ScrollDown => {
                        if app.show_theme_picker {
                            app.theme_cursor_next();
                        } else if app.show_slot_picker {
                            app.slot_cursor_next();
                        } else {
                            app.scroll_feed_down(3);
                        }
                    }
                    _ => {}
                },
                Event::Key(key) => {
                    if key.kind != KeyEventKind::Press {
                        continue;
                    }

                    // 1. Popup bantuan
                    if app.show_help {
                        match key.code {
                            KeyCode::Esc
                            | KeyCode::Char('?')
                            | KeyCode::Char('q')
                            | KeyCode::Char('Q') => {
                                app.show_help = false;
                            }
                            _ => {}
                        }
                        continue;
                    }

                    // 2. Popup pilih tema (live preview + auto-save)
                    if app.show_theme_picker {
                        match key.code {
                            KeyCode::Down | KeyCode::Char('j') => app.theme_cursor_next(),
                            KeyCode::Up | KeyCode::Char('k') => app.theme_cursor_prev(),
                            KeyCode::Enter => app.confirm_theme_picker(),
                            KeyCode::Esc | KeyCode::Char('t') | KeyCode::Char('T') => {
                                app.cancel_theme_picker();
                            }
                            _ => {}
                        }
                        continue;
                    }

                    // 3. Popup daftar akun/slot (mendukung 20+ akun + ketik untuk cari)
                    if app.show_slot_picker {
                        match key.code {
                            KeyCode::Down => app.slot_cursor_next(),
                            KeyCode::Up => app.slot_cursor_prev(),
                            KeyCode::Enter => app.confirm_slot_picker(),
                            KeyCode::Esc => {
                                app.show_slot_picker = false;
                                app.slot_query.clear();
                            }
                            KeyCode::Backspace => app.slot_query_pop(),
                            KeyCode::Char(c) => app.slot_query_push(c),
                            _ => {}
                        }
                        continue;
                    }

                    // 4. Mode normal
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => {
                            app.should_quit = true;
                        }
                        KeyCode::Char('?') => app.show_help = true,
                        KeyCode::Char('t') | KeyCode::Char('T') => app.open_theme_picker(),
                        KeyCode::Char('s') | KeyCode::Char('S') => app.open_slot_picker(),
                        KeyCode::Char('r') | KeyCode::Char('R') => app.reset_local_counts(),
                        KeyCode::Char('f') | KeyCode::Char('F') => app.cycle_filter(),
                        KeyCode::Char(' ') => app.feed_paused = !app.feed_paused,
                        KeyCode::Up | KeyCode::Char('k') => app.scroll_feed_up(1),
                        KeyCode::Down | KeyCode::Char('j') => app.scroll_feed_down(1),
                        KeyCode::PageUp => app.scroll_feed_up(5),
                        KeyCode::PageDown => app.scroll_feed_down(5),
                        KeyCode::Home | KeyCode::Char('g') => app.scroll_feed_top(),
                        KeyCode::End | KeyCode::Char('G') => app.scroll_feed_bottom(),
                        KeyCode::Char('0') => app.inspected_slot = None,
                        KeyCode::Char(c) if ('1'..='9').contains(&c) => {
                            app.inspected_slot = c.to_digit(10).map(|d| d as usize);
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }

    restore_terminal();
    terminal.show_cursor()?;
    Ok(())
}
