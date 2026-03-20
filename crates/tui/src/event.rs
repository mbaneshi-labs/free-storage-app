//! Event handling for the TUI.
//!
//! Spawns a background thread that polls crossterm events and emits periodic
//! tick events on a channel.

use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use color_eyre::eyre::Result;
use crossterm::event::{self, KeyEvent};

/// Tick interval — 250 ms (4 ticks per second).
const TICK_RATE: Duration = Duration::from_millis(250);

/// Events produced by the event loop.
#[derive(Debug)]
pub enum Event {
    /// A keyboard event.
    Key(KeyEvent),
    /// Periodic tick for animations / live updates.
    Tick,
    /// Terminal was resized (width, height).
    Resize(#[allow(dead_code)] u16, #[allow(dead_code)] u16),
}

/// Manages event polling in a background thread.
pub struct EventHandler {
    rx: mpsc::Receiver<Event>,
    // Keep the handle so the thread lives as long as EventHandler.
    _tx: mpsc::Sender<Event>,
}

impl EventHandler {
    /// Create a new event handler. Spawns a polling thread immediately.
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        let event_tx = tx.clone();

        thread::spawn(move || {
            let mut last_tick = Instant::now();
            loop {
                let timeout = TICK_RATE
                    .checked_sub(last_tick.elapsed())
                    .unwrap_or(Duration::ZERO);

                if event::poll(timeout).unwrap_or(false) {
                    match event::read() {
                        Ok(event::Event::Key(key)) => {
                            // Only send key-press events (not release/repeat).
                            if key.kind == event::KeyEventKind::Press {
                                if event_tx.send(Event::Key(key)).is_err() {
                                    return;
                                }
                            }
                        }
                        Ok(event::Event::Resize(w, h)) => {
                            if event_tx.send(Event::Resize(w, h)).is_err() {
                                return;
                            }
                        }
                        _ => {}
                    }
                }

                if last_tick.elapsed() >= TICK_RATE {
                    if event_tx.send(Event::Tick).is_err() {
                        return;
                    }
                    last_tick = Instant::now();
                }
            }
        });

        Self { rx, _tx: tx }
    }

    /// Block until the next event is available.
    pub fn next(&self) -> Result<Event> {
        Ok(self.rx.recv()?)
    }
}
