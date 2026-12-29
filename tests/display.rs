use taskbar_cat::{Command, Session, Taskbar};

fn contact(cat: &Session) -> i32 {
    let view = cat.view().unwrap();
    view.y
        + view
            .pixels
            .chunks(view.width as usize)
            .rposition(|r| r.iter().any(|p| p >> 24 != 0))
            .unwrap() as i32
        + 1
}

#[test]
fn physical_layout_changes_keep_contact_when_resting_and_falling() {
    let mut cat = Session::controlled(Taskbar {
        left: 0,
        right: 1920,
        top: 1040,
    })
    .unwrap();
    for (right, top) in [(1920, 1040), (2400, 1300), (2880, 1560), (1280, 680)] {
        cat.set_taskbar(Some(Taskbar {
            left: 0,
            right,
            top,
        }))
        .unwrap();
        assert_eq!(contact(&cat), top);
        let v = cat.view().unwrap();
        let p = v.pixels.iter().position(|p| p >> 24 != 0).unwrap() as i32;
        let (x, y) = (v.x + p % v.width, v.y + p / v.width);
        assert!(cat.grab(x, y));
        cat.drag_to(x, y - 400);
        cat.release();
        cat.tick(0.1);
        cat.set_taskbar(Some(Taskbar {
            left: 0,
            right: right / 2,
            top: top - 100,
        }))
        .unwrap();
        cat.tick(10.0);
        assert_eq!(contact(&cat), top - 100);
        let v = cat.view().unwrap();
        assert!(v.x >= 0 && v.x + v.width <= right / 2);
    }
}

#[test]
fn unavailable_taskbar_suspends_and_recovers_without_overriding_hide() {
    let area = Taskbar {
        left: 0,
        right: 1920,
        top: 1040,
    };
    let mut cat = Session::new(area).unwrap();
    cat.set_taskbar(None).unwrap();
    assert!(cat.view().is_none());
    assert!(!cat.is_animating());
    cat.tick(100.0);
    cat.set_taskbar(Some(area)).unwrap();
    assert_eq!(contact(&cat), area.top);
    cat.apply(Command::Hide);
    cat.set_taskbar(None).unwrap();
    cat.set_taskbar(Some(Taskbar {
        right: 1280,
        top: 680,
        ..area
    }))
    .unwrap();
    assert!(
        cat.view().is_none(),
        "shell recovery must not override Hide"
    );
    cat.apply(Command::Show);
    assert_eq!(contact(&cat), 680);
    assert!(
        cat.set_taskbar(Some(Taskbar { right: 10, ..area }))
            .is_err()
    );
    assert!(cat.view().is_none());
    cat.set_taskbar(Some(area)).unwrap();
    assert_eq!(contact(&cat), 1040);
}
