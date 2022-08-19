use crossterm::event::{Event, KeyCode};
use crossterm::{ExecutableCommand, event};
use crossterm::cursor::{Hide, Show};
use crossterm::terminal::{self, EnterAlternateScreen, LeaveAlternateScreen};
use rusty_audio::Audio;
use std::error::Error;
use std::io;
use std::time::Duration;

/* 
    Returns a Result<T, E> so that it is possible to us "?" ergonomically.
    We don't care about the Type for success (T).
    For the type of Err (E) use a Box with dynamic Error.
    
    Box<T>, casually referred to as a ‘box’, provides the simplest form of heap allocation in Rust. 
    Boxes provide ownership for this allocation, and drop their contents when they go out of scope. 
    Boxes also ensure that they never allocate more than isize::MAX bytes
*/
fn main() -> Result <(), Box<dyn Error>>{
    /* Setup */
    // Audio
    let mut audio = Audio::new();
    audio.add("explode", "sounds/explode.wav");
    audio.add("lose", "sounds/lose.wav");
    audio.add("move", "sounds/move.wav");
    audio.add("pew", "sounds/pew.wav");
    audio.add("startup", "sounds/startup.wav");
    audio.add("win", "sounds/win.wav");
    audio.play("startup");

    // Terminal
    let mut stdout = io::stdout();
    terminal::enable_raw_mode()?; // ? operators will cause crash if there is an error
    stdout.execute(EnterAlternateScreen)?; // Similar to how VIM enters its own screen.
    stdout.execute(Hide)?; // hide the mouse


    /* Game Loop */
    'gameloop: loop {
        // Input
        while event::poll(Duration::default())? {
            if let Event::Key(key_event) = event::read()? {
                match key_event.code {
                    KeyCode::Esc | KeyCode::Char('q') => {
                        audio.play("lose");
                        break 'gameloop;
                    },
                    _ => {}
                }
            }
        }
    }

    /* Cleanup */
    // Audio system plays audio in second thread so lets sync before exiting:
    audio.wait();

    // Restore terminal
    stdout.execute(Show)?;
    stdout.execute(LeaveAlternateScreen)?;
    terminal::disable_raw_mode()?;

    // Return
    Ok(())
}
