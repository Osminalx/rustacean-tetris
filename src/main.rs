mod board;
mod render;
mod shapes;

use std::io::{self, stdout};
use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};

use crate::board::Board;
use crate::shapes::{Piece, can_place};

struct TerminalGuard;

impl TerminalGuard {
    fn new() -> io::Result<Self> {
        enable_raw_mode()?;
        execute!(stdout(), EnterAlternateScreen)?;
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(stdout(), LeaveAlternateScreen);
    }
}

//
// fn render(out: &mut impl Write) -> io::Result<()> {
//     execute!(out, MoveTo(0, 0), Clear(ClearType::All),)?;
//     Ok(())
// }

fn main() -> std::io::Result<()> {
    const GRAVITY_INTERVAL: Duration = Duration::from_millis(500);
    let _guard = TerminalGuard::new()?;
    let mut last_frame = Instant::now();
    let mut acc = Duration::ZERO;
    let mut out = stdout();
    let mut board = Board::new();
    let mut piece = Piece::random();

    loop {
        let now = Instant::now();
        acc += now - last_frame;
        last_frame = now;

        if event::poll(Duration::from_millis(16))?
            && let Event::Key(key) = event::read()?
        {
            match key.code {
                KeyCode::Char('q') => break,
                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => break,
                KeyCode::Char(' ') => {
                    piece.place_at_bottom(&mut board);
                    piece = Piece::random();
                }
                KeyCode::Left if can_place(&board, &piece, piece.x - 1, piece.y) => {
                    piece.x -= 1;
                }
                KeyCode::Right if can_place(&board, &piece, piece.x + 1, piece.y) => {
                    piece.x += 1;
                }
                KeyCode::Down if can_place(&board, &piece, piece.x, piece.y + 1) => {
                    acc += Duration::from_millis(1000)
                }

                _ => {}
            }
        }

        while acc >= GRAVITY_INTERVAL {
            if can_place(&board, &piece, piece.x, piece.y + 1) {
                piece.y += 1;
            } else {
                piece.lock(&mut board);
                piece = Piece::random();
            }
            acc -= GRAVITY_INTERVAL;
        }

        render::draw(&board, &piece, &mut out)?
    }
    Ok(())
}
