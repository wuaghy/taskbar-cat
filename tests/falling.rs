use taskbar_cat::{Command, Session, Taskbar};

fn session() -> Session {
    Session::new(Taskbar {
        left: 0,
        right: 1920,
        top: 1040,
    })
    .unwrap()
}

fn lift(cat: &mut Session, height: i32) {
    let view = cat.view().unwrap();
    let point = view
        .pixels
        .iter()
        .position(|pixel| pixel >> 24 != 0)
        .unwrap() as i32;
    let (x, y) = (view.x + point % view.width, view.y + point / view.width);
    assert!(cat.grab(x, y));
    cat.drag_to(x, y - height);
}

fn feet(cat: &Session) -> i32 {
    let v = cat.view().unwrap();
    v.y + v
        .pixels
        .chunks(v.width as usize)
        .rposition(|row| row.iter().any(|p| p >> 24 != 0))
        .unwrap() as i32
        + 1
}

#[test]
fn grip_tracks_cursor_then_falls_faster_without_horizontal_throw() {
    let mut cat = session();
    let initial = cat.view().unwrap();
    let (start_x, start_y) = (initial.x, initial.y);
    assert!(
        !cat.grab(start_x, start_y),
        "transparent padding is not draggable"
    );
    lift(&mut cat, 400);
    assert_eq!(cat.view().unwrap().y, start_y - 400);
    cat.tick(2.0);
    assert_eq!(
        cat.view().unwrap().y,
        start_y - 400,
        "holding suspends gravity"
    );
    cat.release();
    let drop = cat.view().unwrap().y;
    cat.tick(0.1);
    let first = cat.view().unwrap().y;
    cat.tick(0.1);
    let second = cat.view().unwrap().y;
    assert!(second - first > first - drop);
    assert_eq!(cat.view().unwrap().x, start_x);
    cat.tick(5.0);
    assert_eq!(feet(&cat), 1040);
    let landing = cat.view().unwrap().pixels.to_vec();
    cat.tick(0.2);
    assert_eq!(feet(&cat), 1040);
    assert_ne!(cat.view().unwrap().pixels, landing);
    let resting = cat.view().unwrap().pixels.to_vec();
    cat.tick(0.5);
    assert!(
        cat.view().unwrap().pixels == resting,
        "landing does not repeat during the pause"
    );
}

#[test]
fn higher_drop_takes_longer_and_regrabbing_replaces_the_drop_point() {
    let (mut low, mut high) = (session(), session());
    lift(&mut low, 100);
    lift(&mut high, 600);
    low.release();
    high.release();
    low.tick(0.4);
    high.tick(0.4);
    assert_eq!(feet(&low), 1040);
    assert!(feet(&high) < 1040);
    lift(&mut high, 0);
    let v = high.view().unwrap();
    let p = v.pixels.iter().position(|p| p >> 24 != 0).unwrap() as i32;
    let (x, y) = (v.x + p % v.width, v.y + p / v.width);
    high.drag_to(x + 200, y - 100);
    let new_x = high.view().unwrap().x;
    high.release();
    high.tick(10.0);
    assert_eq!(high.view().unwrap().x, new_x);
    assert_eq!(feet(&high), 1040);
}

#[test]
fn screen_corners_capture_loss_and_hiding_are_recoverable() {
    let mut cat = session();
    for x in [i32::MIN, i32::MAX] {
        lift(&mut cat, 200);
        cat.drag_to(x, i32::MAX);
        cat.release(); // host uses the same event for capture loss
        let v = cat.view().unwrap();
        assert!(v.x >= 0 && v.x + v.width <= 1920);
        assert_eq!(feet(&cat), 1040);
        cat.tick(1.0);
    }
    lift(&mut cat, 300);
    cat.release();
    cat.apply(Command::Hide);
    cat.tick(100.0);
    cat.apply(Command::Show);
    assert_eq!(feet(&cat), 1040);
    lift(&mut cat, 100);
}

#[test]
fn elapsed_partition_does_not_change_free_fall() {
    let (mut one, mut many) = (session(), session());
    lift(&mut one, 600);
    lift(&mut many, 600);
    one.release();
    many.release();
    one.tick(0.3);
    for _ in 0..30 {
        many.tick(0.01);
    }
    assert_eq!(one.view().unwrap().y, many.view().unwrap().y);
    let y = one.view().unwrap().y;
    for dt in [f64::NAN, f64::INFINITY, -1.0] {
        one.tick(dt);
    }
    assert_eq!(one.view().unwrap().y, y);
}
