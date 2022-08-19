use std::{time::Duration, cmp::max};

use rusty_time::timer::Timer;

use crate::{NUM_ROWS, NUM_COLS, frame::{Drawable, Frame}};

pub struct Invader {
    pub x: usize, 
    pub y: usize,
}

pub struct Invaders {
    pub army: Vec<Invader>,
    move_timer: Timer,
    direction: i32,
}

impl Invaders{
    pub fn new() -> Self {
        let mut army = Vec::new();
        for x in 0..NUM_COLS {
            for y in 0..NUM_ROWS {
                if (x > 1) // no invaders at the very left edge
                && (x < NUM_COLS - 2) // no invaders at the very right edge
                && (y > 0) // no invaders at the very top
                && (y < 9) // no invaders after row 8
                && (x % 2 == 0) // invaders only at (even, even) tiles
                && (y % 2 == 0){
                    army.push(Invader {x, y});
                }
            }
        }
        // Return
        Self {army,
              move_timer: Timer::from_millis(2000),
              direction: 1,}
    }

    pub fn update(&mut self, delta: Duration) -> bool {
        self.move_timer.update(delta);

        if self.move_timer.ready{
            self.move_timer.reset();
            let mut downwards = false;
            if self.direction == -1 { // going left
                let min_x = self.army.iter().map(|invader| invader.x).min().unwrap_or(0);
                if min_x == 0 { // reach left bound, so flip and go down
                    self.direction = 1;
                    downwards = true;
                }
            } else { // going right
                let max_x = self.army.iter().map(|invader| invader.x).max().unwrap_or(0);
                if max_x == NUM_COLS - 1 { //reached right bound, so flip and go down
                    self.direction = -1;
                    downwards = true;
                }
            }
            if downwards { // increase speed when going downwards downto 250 ms
                let new_duration = max(self.move_timer.duration.as_millis() - 250, 250);
                self.move_timer = Timer::from_millis(new_duration as u64);
                for invader in self.army.iter_mut() {
                    invader.y += 1;
                }
            } else {
                for invader in self.army.iter_mut() {
                    invader.x = ((invader.x as i32) + self.direction) as usize; // casting to i32 to be able to add a negative number
                }
            }
            return true;
        }
        return false;
    }

    pub fn all_killed(&self) -> bool {
        self.army.is_empty()
    }

    pub fn reached_bottom(&self) -> bool {
        self.army.iter().map(|invader| invader.y).max().unwrap_or(0) >= NUM_ROWS - 1
    }

    pub fn kill_invader_at(&mut self, x: usize, y: usize) -> bool {
        if let Some(idx) = self
            .army
            .iter()
            .position(|invader| (invader.x == x) && (invader.y == y)) {
                self.army.remove(idx);
                true
            } else {
                false
            }
    }
}

impl Drawable for Invaders {
    fn draw(&self, frame: &mut Frame) {
        for invader in self.army.iter() {
            frame[invader.x][invader.y] = if (self.move_timer.time_left.as_secs_f32()
                                            / self.move_timer.duration.as_secs_f32()) > 0.5 {
                                                "x"
                                            } else {
                                                "+"   
                                            };
        }
    }
}