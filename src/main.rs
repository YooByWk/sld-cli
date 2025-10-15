mod app; // App (Model), Msg, Update
mod model;
mod ui; // View

use std::error::Error;
use std::io::stdout;
use std::time::Duration;

use crate::app::{App, Msg, Update};
use crate::ui::ui;
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use crossterm::terminal::ClearType;
use ratatui::{Terminal, backend::CrosstermBackend};

fn main() -> Result<(), Box<dyn Error>> {
    let mut app = match App::new() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("SLD TUI 초기화 오류 {}", e);
            return Ok(());
        }
    };

    // 환경설정
    enable_raw_mode()?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    execute!(terminal.backend_mut(), EnterAlternateScreen, crossterm::terminal::Clear(ClearType::All))?;
    let res = run_loop(&mut terminal, &mut app);
    execute!(terminal.backend_mut(), crossterm::terminal::Clear(ClearType::All), crossterm::cursor::MoveTo(0, 0), LeaveAlternateScreen)?;
    disable_raw_mode()?;

    if let Err(e) = res {
        eprintln!("실행 중 치명적 오류가 발생했습니다. {}", e);
    }
    Ok(())
}

fn run_loop<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
) -> Result<(), Box<dyn Error>> {
    loop {
        terminal.draw(|f| ui(f, app))?;

        if event::poll(Duration::from_millis(250))? {
            if let Event::Key(key) = event::read()? {
                let msg = match key.code {
                    KeyCode::Char('q') => return Ok(()),
                    KeyCode::Char('r') => Msg::HandleAddRoot,
                    KeyCode::Up => Msg::MoveUp,
                    KeyCode::Down => Msg::MoveDown,
                    KeyCode::Enter => Msg::HandleEditContent,
                    KeyCode::Char('c') => Msg::HandleAddChild,
                    KeyCode::Char('d') | KeyCode::Char('k') => Msg::ToggleStatus,
                    KeyCode::Char('h') => Msg::ToggleShowDone,
                    KeyCode::Char('y') => Msg::HandleCopyId,
                    KeyCode::Char('e') => Msg::HandleExport,
                    KeyCode::Left => Msg::MoveLeft,
                    KeyCode::Right => Msg::MoveRight,
                    KeyCode::Char('?') => Msg::ToggleHelpMessage,
                    KeyCode::Char(';') => Msg::ForceRerender,
                    _ => continue, // 처리되지 않은 키 무시
                };

                app.update(msg)?;
                terminal.draw(|f| ui(f, app))?;
            }
        }
    }
}
