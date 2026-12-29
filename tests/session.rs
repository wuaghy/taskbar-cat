use taskbar_cat::{Command, Session, Taskbar};

#[test]
fn cat_stands_on_taskbar_without_using_its_transparent_padding_as_feet() {
    let session = Session::new(Taskbar {
        left: 0,
        top: 1040,
        right: 1920,
    })
    .unwrap();
    let view = session.view().unwrap();
    let bottom_pixel = view
        .pixels
        .chunks(view.width as usize)
        .rposition(|row| row.iter().any(|pixel| pixel >> 24 != 0))
        .unwrap() as i32;

    assert_eq!(view.y + bottom_pixel + 1, 1040);
    assert!(view.y + view.height > 1040, "fixture has bottom padding");
    assert!(view.x >= 0 && view.x + view.width <= 1920);
}

#[test]
fn tray_commands_hide_restore_and_exit_the_session() {
    let mut session = Session::new(Taskbar {
        left: 0,
        top: 1040,
        right: 1920,
    })
    .unwrap();
    let position = (session.view().unwrap().x, session.view().unwrap().y);

    session.apply(Command::Hide);
    assert!(session.view().is_none());
    assert!(session.is_running());

    session.apply(Command::Show);
    let restored = session.view().unwrap();
    assert_eq!((restored.x, restored.y), position);

    session.apply(Command::Quit);
    assert!(session.view().is_none());
    assert!(!session.is_running());
    session.apply(Command::Show);
    assert!(session.view().is_none(), "quit is terminal");
}

#[test]
fn invalid_taskbar_bounds_do_not_create_an_unreachable_cat() {
    for taskbar in [
        Taskbar {
            left: 20,
            right: 10,
            top: 1040,
        },
        Taskbar {
            left: 0,
            right: 50,
            top: 1040,
        },
        Taskbar {
            left: 0,
            right: 1920,
            top: i32::MIN,
        },
    ] {
        assert!(Session::new(taskbar).is_err());
    }
}

#[test]
fn screen_coordinates_can_be_negative() {
    let session = Session::new(Taskbar {
        left: -1920,
        right: 0,
        top: 0,
    })
    .unwrap();
    let view = session.view().unwrap();
    let feet = view
        .pixels
        .chunks(view.width as usize)
        .rposition(|row| row.iter().any(|pixel| pixel >> 24 != 0))
        .unwrap() as i32
        + 1;
    assert_eq!(view.x, -1920 + (1920 - view.width) / 2);
    assert_eq!(view.y + feet, 0);
}
