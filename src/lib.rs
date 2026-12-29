//! Taskbar Cat's observable session and Windows host.

mod sprite;

#[cfg(windows)]
mod startup;

#[cfg(windows)]
pub mod windows;

#[derive(Clone, Copy)]
pub struct Taskbar {
    pub left: i32,
    pub top: i32,
    pub right: i32,
}

pub struct View<'a> {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    /// Top-down, premultiplied BGRA pixels; transparent pixels are zero.
    pub pixels: &'a [u32],
}

pub struct Session {
    x: f64,
    y: f64,
    taskbar: Taskbar,
    feet: i32,
    grip: Option<(f64, f64)>,
    falling: bool,
    velocity: f64,
    landing: f64,
    sprite: sprite::Sprite,
    visible: bool,
    running: bool,
}

#[derive(Clone, Copy)]
pub enum Command {
    Hide,
    Show,
    Quit,
}

impl Session {
    pub fn new(taskbar: Taskbar) -> Result<Self, &'static str> {
        let sprite = sprite::cat();
        let available = i64::from(taskbar.right) - i64::from(taskbar.left);
        if available < i64::from(sprite.width) {
            return Err("The taskbar is too narrow to place the cat.");
        }
        let feet = sprite
            .pixels
            .chunks(sprite.width as usize)
            .rposition(|row| row.iter().any(|pixel| pixel >> 24 != 0))
            .ok_or("The cat has no visible pixels.")? as i32
            + 1;
        let y = taskbar
            .top
            .checked_sub(feet)
            .ok_or("The taskbar position is out of range.")?;
        Ok(Self {
            x: (i64::from(taskbar.left) + (available - i64::from(sprite.width)) / 2) as f64,
            y: f64::from(y),
            taskbar,
            feet,
            grip: None,
            falling: false,
            velocity: 0.0,
            landing: 0.0,
            sprite,
            visible: true,
            running: true,
        })
    }

    pub fn view(&self) -> Option<View<'_>> {
        (self.visible && self.running).then_some(View {
            x: self.x.round() as i32,
            y: self.y.round() as i32,
            width: self.sprite.width,
            height: self.sprite.height,
            pixels: &self.sprite.pixels,
        })
    }

    pub fn apply(&mut self, command: Command) {
        match command {
            Command::Hide => {
                self.release();
                self.visible = false;
            }
            Command::Show => {
                self.visible = true;
                self.grip = None;
                self.falling = false;
                self.y = f64::from(self.taskbar.top - self.feet);
                self.set_landing(false);
            }
            Command::Quit => self.running = false,
        }
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    /// Screen coordinates, matching the physical-pixel desktop host.
    pub fn grab(&mut self, x: i32, y: i32) -> bool {
        let Some(view) = self.view() else {
            return false;
        };
        let (local_x, local_y) = (
            i64::from(x) - i64::from(view.x),
            i64::from(y) - i64::from(view.y),
        );
        if local_x < 0
            || local_y < 0
            || local_x >= i64::from(view.width)
            || local_y >= i64::from(view.height)
            || view.pixels[(local_y * i64::from(view.width) + local_x) as usize] >> 24 == 0
        {
            return false;
        }
        self.grip = Some((f64::from(x) - self.x, f64::from(y) - self.y));
        self.velocity = 0.0;
        self.falling = false;
        // Keep the held pose unchanged so the point under the cursor does not jump.
        self.landing = 0.0;
        true
    }

    pub fn drag_to(&mut self, x: i32, y: i32) {
        if let Some((dx, dy)) = self.grip {
            self.x = (f64::from(x) - dx).clamp(
                f64::from(self.taskbar.left),
                f64::from(self.taskbar.right - self.sprite.width),
            );
            self.y = (f64::from(y) - dy).clamp(
                0.0_f64.min(f64::from(self.taskbar.top - self.feet)),
                f64::from(self.taskbar.top - self.feet),
            );
        }
    }

    pub fn release(&mut self) {
        if self.grip.take().is_some() {
            self.set_landing(false);
            self.falling = true;
            self.velocity = 0.0;
            self.tick(0.0);
        }
    }

    /// Advance by elapsed seconds, including delayed frames without tunnelling.
    pub fn tick(&mut self, seconds: f64) {
        if !seconds.is_finite()
            || seconds < 0.0
            || !self.visible
            || !self.running
            || self.grip.is_some()
        {
            return;
        }
        if self.falling {
            const GRAVITY: f64 = 1800.0;
            self.y += self.velocity * seconds + 0.5 * GRAVITY * seconds * seconds;
            self.velocity += GRAVITY * seconds;
            if self.y >= f64::from(self.taskbar.top - self.feet) {
                self.y = f64::from(self.taskbar.top - self.feet);
                self.falling = false;
                self.velocity = 0.0;
                self.set_landing(true);
            }
        } else if self.landing > 0.0 {
            self.landing -= seconds;
            if self.landing <= 0.0 {
                self.set_landing(false);
            }
        }
    }

    pub fn is_animating(&self) -> bool {
        self.visible && self.running && (self.falling || self.landing > 0.0)
    }

    fn set_landing(&mut self, landing: bool) {
        self.sprite = if landing {
            sprite::landing()
        } else {
            sprite::cat()
        };
        self.landing = if landing { 0.18 } else { 0.0 };
    }
}
