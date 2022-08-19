use std::error::Error;
use rusty_audio::Audio;

/* 
    Returns a Result<T, E> so that it is possible to us "?" ergonomically.
    We don't care about the Type for success (T).
    For the type of Err (E) use a Box with dynamic Error.
    
    Box<T>, casually referred to as a ‘box’, provides the simplest form of heap allocation in Rust. 
    Boxes provide ownership for this allocation, and drop their contents when they go out of scope. 
    Boxes also ensure that they never allocate more than isize::MAX bytes
*/
fn main() -> Result <(), Box<dyn Error>>{
    let mut audio = Audio::new();
    audio.add("explode", "sounds/explode.wav");
    audio.add("lose", "sounds/lose.wav");
    audio.add("move", "sounds/move.wav");
    audio.add("pew", "sounds/pew.wav");
    audio.add("startup", "sounds/startup.wav");
    audio.add("win", "sounds/win.wav");
    audio.play("startup");

    // Audio system plays audio in second thread so lets sync before exiting:
    audio.wait();

    // Return
    Ok(())
}
