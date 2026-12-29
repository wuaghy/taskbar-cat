use taskbar_cat::{Activity, Command, Session, Taskbar};

fn cat() -> Session {
    Session::new(Taskbar {
        left: 0,
        top: 1040,
        right: 400,
    })
    .unwrap()
}
fn contact(cat: &Session) -> i32 {
    let v = cat.view().unwrap();
    v.y + v
        .pixels
        .chunks(v.width as usize)
        .rposition(|row| row.iter().any(|p| p >> 24 != 0))
        .unwrap() as i32
        + 1
}
fn grab(cat: &mut Session) {
    let v = cat.view().unwrap();
    let point = v.pixels.iter().position(|p| p >> 24 != 0).unwrap() as i32;
    assert!(cat.grab(v.x + point % v.width, v.y + point / v.width));
}

#[test]
fn choices_produce_distinct_poses_speeds_and_a_landed_jump() {
    let mut cat = cat();
    let rest = cat.view().unwrap().pixels.to_vec();
    cat.choose_activity(Activity::Walk);
    let walking = cat.view().unwrap().pixels.to_vec();
    let x = cat.view().unwrap().x;
    cat.tick(0.2);
    let walk_distance = cat.view().unwrap().x - x;
    assert_ne!(rest, walking);
    assert!(cat.view().unwrap().pixels != walking, "walk is animated");
    assert_eq!(contact(&cat), 1040);
    cat.choose_activity(Activity::Run);
    let running = cat.view().unwrap().pixels.to_vec();
    assert_ne!(walking, running);
    let x = cat.view().unwrap().x;
    cat.tick(0.2);
    assert!(cat.view().unwrap().x - x > walk_distance);
    assert_eq!(contact(&cat), 1040);
    cat.choose_activity(Activity::Jump);
    cat.tick(0.15);
    assert!(contact(&cat) < 1040);
    cat.tick(1.0);
    assert_eq!(contact(&cat), 1040);
    cat.tick(0.2);
    let x = cat.view().unwrap().x;
    cat.tick(0.5);
    assert_eq!(cat.view().unwrap().x, x, "pause after landing");
}

#[test]
fn both_ends_turn_the_cat_without_leaving_the_play_area() {
    let mut cat = cat();
    cat.choose_activity(Activity::Run);
    let mut last = cat.view().unwrap().x;
    let mut last_direction = 1;
    let mut turns = 0;
    for _ in 0..1000 {
        cat.tick(0.02);
        let view = cat.view().unwrap();
        assert!(view.x >= 0 && view.x + view.width <= 400);
        if view.x != last {
            let direction = (view.x - last).signum();
            if direction != last_direction {
                turns += 1;
            }
            last_direction = direction;
        }
        last = view.x;
        cat.choose_activity(Activity::Run);
    }
    assert!(turns >= 2);
}

#[test]
fn every_activity_is_interruptible_and_hidden_time_is_paused() {
    for choice in [
        Activity::Rest,
        Activity::Walk,
        Activity::Run,
        Activity::Jump,
    ] {
        let mut cat = cat();
        cat.choose_activity(choice);
        cat.tick(0.1);
        grab(&mut cat);
        let view = cat.view().unwrap();
        let (x, y) = (view.x, view.y);
        cat.tick(2.0);
        let view = cat.view().unwrap();
        assert_eq!((view.x, view.y), (x, y));
        cat.release();
        cat.tick(2.0);
        cat.tick(0.2);
        assert_eq!(contact(&cat), 1040);
        cat.choose_activity(Activity::Walk);
        cat.tick(0.2);
        assert_ne!(
            cat.view().unwrap().x,
            x,
            "activity can resume after release"
        );
        cat.apply(Command::Hide);
        cat.tick(1000.0);
        cat.apply(Command::Show);
        assert_eq!(contact(&cat), 1040);
    }
}

#[test]
fn seeded_autonomy_replays_all_four_observable_behaviors() {
    let area = Taskbar {
        left: 0,
        right: 1920,
        top: 1040,
    };
    let (mut one, mut two) = (
        Session::with_seed(area, 1).unwrap(),
        Session::with_seed(area, 1).unwrap(),
    );
    let mut seen = [false; 4];
    for _ in 0..1600 {
        let x = one.view().unwrap().x;
        one.tick(0.05);
        two.tick(0.05);
        let (a, b) = (one.view().unwrap(), two.view().unwrap());
        assert_eq!((a.x, a.y), (b.x, b.y));
        assert!(
            a.pixels == b.pixels,
            "seed and time reproduce the same rendered sequence"
        );
        let speed = (a.x - x).abs();
        if contact(&one) < 1040 {
            seen[3] = true;
        } else if speed >= 6 {
            seen[2] = true;
        } else if speed > 0 {
            seen[1] = true;
        } else {
            seen[0] = true;
        }
    }
    assert!(seen.into_iter().all(|observed| observed));
}

#[test]
fn leftward_landing_preserves_the_mirrored_artwork() {
    let (mut left, mut right) = (cat(), cat());
    left.choose_activity(Activity::Run);
    left.tick(1.1);
    let x = left.view().unwrap().x;
    left.tick(0.1);
    assert!(
        left.view().unwrap().x < x,
        "fixture is facing left after the right boundary"
    );
    for cat in [&mut left, &mut right] {
        let v = cat.view().unwrap();
        let p = v.pixels.iter().position(|p| p >> 24 != 0).unwrap() as i32;
        let (x, y) = (v.x + p % v.width, v.y + p / v.width);
        assert!(cat.grab(x, y));
        cat.drag_to(x, y - 200);
        cat.release();
        cat.tick(1.0);
    }
    let a = left.view().unwrap();
    let b = right.view().unwrap();
    for (a, b) in a
        .pixels
        .chunks(a.width as usize)
        .zip(b.pixels.chunks(b.width as usize))
    {
        assert!(
            a.iter().eq(b.iter().rev()),
            "landing keeps the previous facing"
        );
    }
}
