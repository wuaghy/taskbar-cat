//! Taskbar Cat's observable session and Windows host.

mod sprite;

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
    x: i32,
    y: i32,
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
            x: (i64::from(taskbar.left) + (available - i64::from(sprite.width)) / 2) as i32,
            y,
            sprite,
            visible: true,
            running: true,
        })
    }

    pub fn view(&self) -> Option<View<'_>> {
        (self.visible && self.running).then_some(View {
            x: self.x,
            y: self.y,
            width: self.sprite.width,
            height: self.sprite.height,
            pixels: &self.sprite.pixels,
        })
    }

    pub fn apply(&mut self, command: Command) {
        match command {
            Command::Hide => self.visible = false,
            Command::Show => self.visible = true,
            Command::Quit => self.running = false,
        }
    }

    pub fn is_running(&self) -> bool {
        self.running
    }
}
