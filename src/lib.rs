//! Taskbar Cat's observable session and Windows host.

mod sprite;

#[cfg(windows)]
mod startup;

#[cfg(windows)]
pub mod windows;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    activity: Activity,
    activity_left: f64,
    direction: f64,
    animation_time: f64,
    random: u64,
    autonomous: bool,
    sprite: sprite::Sprite,
    visible: bool,
    available: bool,
    running: bool,
}

#[derive(Clone, Copy)]
pub enum Command {
    Hide,
    Show,
    Quit,
}

/// An activity choice; time and choices can be controlled independently in tests.
#[derive(Clone, Copy)]
pub enum Activity {
    Rest,
    Walk,
    Run,
    Jump,
}

impl Session {
    pub fn new(taskbar: Taskbar) -> Result<Self, &'static str> {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1, |time| time.as_nanos() as u64);
        Self::with_seed(taskbar, seed)
    }

    pub fn with_seed(taskbar: Taskbar, seed: u64) -> Result<Self, &'static str> {
        let sprite = sprite::pose(Activity::Rest, 0, false);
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
            activity: Activity::Rest,
            activity_left: 3.0,
            direction: 1.0,
            animation_time: 0.0,
            random: seed.max(1),
            autonomous: true,
            sprite,
            visible: true,
            available: true,
            running: true,
        })
    }

    pub fn view(&self) -> Option<View<'_>> {
        (self.visible && self.running && self.available).then(|| self.frame())
    }

    pub(crate) fn frame(&self) -> View<'_> {
        View {
            x: self.x.round() as i32,
            y: self.y.round() as i32,
            width: self.sprite.width,
            height: self.sprite.height,
            pixels: &self.sprite.pixels,
        }
    }

    /// Use only explicitly supplied activity choices, independent of desktop scheduling delays.
    pub fn controlled(taskbar: Taskbar) -> Result<Self, &'static str> {
        let mut session = Self::with_seed(taskbar, 1)?;
        session.autonomous = false;
        Ok(session)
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
                self.begin_rest();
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
            self.begin_rest();
            self.sprite = sprite::pose(Activity::Jump, 0, self.direction < 0.0);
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
            || !self.available
            || self.grip.is_some()
        {
            return;
        }
        if self.falling {
            const GRAVITY: f64 = 1800.0;
            self.y += self.velocity * seconds + 0.5 * GRAVITY * seconds * seconds;
            self.velocity += GRAVITY * seconds;
            if self.y >= f64::from(self.taskbar.top - self.feet) && self.velocity >= 0.0 {
                self.y = f64::from(self.taskbar.top - self.feet);
                self.falling = false;
                self.velocity = 0.0;
                self.sprite = sprite::landing(self.direction < 0.0);
                self.landing = 0.18;
            }
        } else if self.landing > 0.0 {
            self.landing -= seconds;
            if self.landing <= 0.0 {
                self.begin_rest();
            }
        } else {
            self.activity_left -= seconds;
            if self.activity_left <= 0.0 && self.autonomous {
                self.random ^= self.random << 13;
                self.random ^= self.random >> 7;
                self.random ^= self.random << 17;
                self.choose_activity(if matches!(self.activity, Activity::Rest) {
                    match self.random % 4 {
                        0 => Activity::Rest,
                        1 => Activity::Walk,
                        2 => Activity::Run,
                        _ => Activity::Jump,
                    }
                } else {
                    Activity::Rest
                });
            } else {
                let speed = match self.activity {
                    Activity::Walk => 45.0,
                    Activity::Run => 150.0,
                    _ => 0.0,
                };
                let span = f64::from(self.taskbar.right)
                    - f64::from(self.taskbar.left)
                    - f64::from(self.sprite.width);
                if speed > 0.0 && span > 0.0 {
                    let offset = self.x - f64::from(self.taskbar.left);
                    let unfolded = if self.direction > 0.0 {
                        offset
                    } else {
                        2.0 * span - offset
                    };
                    let position = (unfolded + speed * seconds).rem_euclid(2.0 * span);
                    self.x = f64::from(self.taskbar.left)
                        + if position <= span {
                            position
                        } else {
                            2.0 * span - position
                        };
                    self.direction = if position < span { 1.0 } else { -1.0 };
                }
                self.animation_time += seconds;
                self.sprite = sprite::pose(
                    self.activity,
                    (self.animation_time * 8.0) as u64,
                    self.direction < 0.0,
                );
            }
        }
    }

    pub fn is_animating(&self) -> bool {
        self.visible && self.running && self.available
    }

    fn begin_rest(&mut self) {
        self.sprite = sprite::pose(Activity::Rest, 0, self.direction < 0.0);
        self.landing = 0.0;
        self.activity = Activity::Rest;
        self.activity_left = 3.0;
        self.animation_time = 0.0;
    }

    pub fn choose_activity(&mut self, activity: Activity) {
        if self.grip.is_some()
            || self.falling
            || self.landing > 0.0
            || !self.visible
            || !self.running
            || !self.available
        {
            return;
        }
        self.activity = activity;
        self.activity_left = match activity {
            Activity::Run => 2.0,
            _ => 3.0,
        };
        self.animation_time = 0.0;
        self.sprite = sprite::pose(activity, 0, self.direction < 0.0);
        if matches!(activity, Activity::Jump) {
            self.falling = true;
            self.velocity = -600.0;
        }
    }

    /// None suspends the scene without losing the user's Hide/Show choice.
    pub fn set_taskbar(&mut self, taskbar: Option<Taskbar>) -> Result<(), &'static str> {
        let Some(taskbar) = taskbar else {
            self.available = false;
            self.grip = None;
            self.falling = false;
            return Ok(());
        };
        let width = i64::from(taskbar.right) - i64::from(taskbar.left);
        let Some(ground) = taskbar.top.checked_sub(self.feet) else {
            self.available = false;
            self.grip = None;
            self.falling = false;
            return Err("The taskbar position is out of range.");
        };
        if width < i64::from(self.sprite.width) {
            self.available = false;
            self.grip = None;
            self.falling = false;
            return Err("The taskbar is too narrow to place the cat.");
        }
        if self.available && self.taskbar == taskbar {
            return Ok(());
        }
        let restored = !self.available;
        self.taskbar = taskbar;
        self.available = true;
        self.x = self.x.clamp(
            f64::from(taskbar.left),
            f64::from(taskbar.right - self.sprite.width),
        );
        if restored || (!self.falling && self.grip.is_none()) {
            self.y = f64::from(ground);
            self.falling = false;
            self.velocity = 0.0;
            self.begin_rest();
        } else {
            self.y = self
                .y
                .clamp(0.0_f64.min(f64::from(ground)), f64::from(ground));
            self.tick(0.0);
        }
        Ok(())
    }
}
