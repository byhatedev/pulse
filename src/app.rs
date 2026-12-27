use crate::{metrics::Metrics, ui};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use std::{
    io,
    time::{Duration, Instant},
};

const INTERVAL: Duration = Duration::from_secs(1);

pub fn run(terminal: &mut ratatui::DefaultTerminal) -> io::Result<()> {
    let mut metrics = Metrics::new();
    let mut next = Instant::now() + INTERVAL;
    let mut scroll = 0usize;
    let mut redraw = true;
    loop {
        if Instant::now() >= next {
            metrics.refresh();
            next = Instant::now() + INTERVAL;
            redraw = true;
        }
        if redraw {
            terminal.draw(|frame| ui::draw(frame, &metrics, &mut scroll))?;
            redraw = false;
        }
        if !event::poll(next.saturating_duration_since(Instant::now()))? {
            continue;
        }
        match event::read()? {
            Event::Resize(..) => redraw = true,
            Event::Key(key) if key.kind != KeyEventKind::Release => {
                match key.code {
                    KeyCode::Char('q' | 'Q') | KeyCode::Esc => return Ok(()),
                    KeyCode::Char('c' | 'C') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        return Ok(());
                    }
                    KeyCode::Up => scroll = scroll.saturating_sub(1),
                    KeyCode::Down => scroll += 1,
                    _ => continue,
                }
                redraw = true;
            }
            _ => {}
        }
    }
}
