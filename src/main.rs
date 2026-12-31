mod app;
mod config;
mod ui;
mod watcher;

use app::App;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io;
use std::time::{Duration, Instant};

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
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
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                match key.code {
                    KeyCode::Char('q') | KeyCode::Char('Q') => app.should_quit = true,
                    KeyCode::Esc => {
                        if app.show_help {
                            app.show_help = false;
                        } else {
                            app.should_quit = true;
                        }
                    }
                    KeyCode::Char('?') => app.show_help = !app.show_help,
                    KeyCode::Char('r') | KeyCode::Char('R') => app.reset_local_counts(),
                    KeyCode::Char('t') | KeyCode::Char('T') => app.next_theme(),
                    KeyCode::Char('f') | KeyCode::Char('F') => app.cycle_filter(),
                    KeyCode::Char(' ') => app.feed_paused = !app.feed_paused,
                    KeyCode::Tab => app.toggle_pane(),
                    KeyCode::Down | KeyCode::Char('j') => app.select_next_model(),
                    KeyCode::Up | KeyCode::Char('k') => app.select_prev_model(),
                    KeyCode::Char('0') => app.inspected_slot = None,
                    KeyCode::Char(c) if ('1'..='5').contains(&c) => {
                        app.inspected_slot = c.to_digit(10).map(|d| d as usize);
                    }
                    _ => {}
                }
            }
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}
