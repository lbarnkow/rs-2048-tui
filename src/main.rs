use color_eyre::eyre::{Context, Result};
use crossterm::event::{self, Event, KeyCode, KeyModifiers};

use crate::{board::Move, controller::Controller, render::render};

mod board;
mod controller;
mod render;

fn main() -> Result<()> {
    color_eyre::install()?;

    let mut terminal = ratatui::init();

    let mut controller = Controller::new();

    loop {
        terminal
            .draw(|frame| render(frame, &controller))
            .with_context(|| "failed to draw frame")?;

        let Ok(e) = event::read() else {
            break;
        };

        if let Event::Key(key_event) = e {
            match (key_event.modifiers, key_event.code) {
                (KeyModifiers::CONTROL, KeyCode::Char('q')) => break,
                (KeyModifiers::NONE, KeyCode::Left) => controller.do_move(Move::Left),
                (KeyModifiers::NONE, KeyCode::Right) => controller.do_move(Move::Right),
                (KeyModifiers::NONE, KeyCode::Up) => controller.do_move(Move::Up),
                (KeyModifiers::NONE, KeyCode::Down) => controller.do_move(Move::Down),
                _ => (),
            }
        }
    }
    ratatui::restore();

    Ok(())
}
