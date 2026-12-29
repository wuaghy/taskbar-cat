pub struct Sprite {
    pub width: i32,
    pub height: i32,
    pub pixels: Vec<u32>,
}

pub fn pose(activity: crate::Activity, frame: u64, mirrored: bool) -> Sprite {
    use crate::Activity;
    let source = cat();
    let mut sprite = Sprite {
        width: source.width,
        height: source.height,
        pixels: vec![0; source.pixels.len()],
    };
    let width = source.width as usize;
    let feet = source
        .pixels
        .chunks(width)
        .rposition(|r| r.iter().any(|p| p >> 24 != 0))
        .unwrap()
        + 1;
    for y in 0..feet {
        for x in 0..width {
            let mut pixel = source.pixels[y * width + x];
            let mut to_y = y;
            let mut to_x = x;
            match activity {
                Activity::Rest => {
                    to_y = feet - 1 - (feet - 1 - y) / 2;
                    if frame % 24 == 16 && pixel == 0xff91_b98c {
                        pixel = 0xff3b_2929;
                    }
                }
                Activity::Walk | Activity::Run => {
                    let lift = if matches!(activity, Activity::Run) {
                        6
                    } else {
                        3
                    };
                    if y >= feet - 9 && (x < width / 2) == frame.is_multiple_of(2) {
                        to_y = y.saturating_sub(lift);
                    }
                    if matches!(activity, Activity::Run) && y < feet / 2 {
                        to_x = (x + 3).min(width - 1);
                    }
                }
                Activity::Jump => {
                    if y >= feet - 12 && x < width / 2 {
                        to_y = y.saturating_sub(6);
                    }
                }
            }
            if mirrored {
                to_x = width - 1 - to_x;
            }
            if pixel >> 24 != 0 {
                sprite.pixels[to_y * width + to_x] = pixel;
            }
        }
    }
    sprite
}

pub fn landing(mirrored: bool) -> Sprite {
    let mut sprite = cat();
    let width = sprite.width as usize;
    let feet = sprite
        .pixels
        .chunks(width)
        .rposition(|row| row.iter().any(|p| p >> 24 != 0))
        .unwrap()
        + 1;
    let source = sprite.pixels.clone();
    sprite.pixels.fill(0);
    for y in 0..feet {
        let to = feet - 1 - (feet - 1 - y) * 4 / 5;
        sprite.pixels[to * width..(to + 1) * width]
            .copy_from_slice(&source[y * width..(y + 1) * width]);
    }
    if mirrored {
        for row in sprite.pixels.chunks_mut(width) {
            row.reverse();
        }
    }
    sprite
}

pub fn cat() -> Sprite {
    // Original placeholder artwork; replace when the visual direction is chosen.
    let rows = [
        "................................",
        "................................",
        "......##...........##...........",
        "......#o#.........#o#...........",
        "......#po#.......#op#...........",
        "......#ppo#######opp#...........",
        "......#oooooooOooooo#...........",
        ".....#oooooooOOOooooo#..........",
        ".....#ooooooooOoooooo#..........",
        ".....#oo##ooooooo##oo#..........",
        ".....#oo#g#ooooo#g#oo#..........",
        ".....#cc##ccpcccc##cc#..........",
        "......#ccccc#cc#cccc#...........",
        ".......#cccc####ccc#............",
        "........##ccccccc##.............",
        ".........#ooooooo#..............",
        "........#oooccoooo#.............",
        "........#oocccoooo#......###....",
        ".......#oocccccoooo#....#ooo#...",
        ".......#oocccccoooo#....#oOo#...",
        ".......#oocccccooOo#....#ooo#...",
        ".......#oocccccoooo#....#oOo#...",
        ".......#oocccccooOo#....#ooo#...",
        ".......#ooocccooooo#####ooo#....",
        ".......#oooooooOooooOooooo#.....",
        ".......#oo#oooo#oooooooo#.......",
        ".......#cc#cccc#cccccc##........",
        ".......################........",
        "................................",
        "................................",
        "................................",
        "................................",
    ];
    const SCALE: usize = 3;
    let width = 32 * SCALE;
    let height = rows.len() * SCALE;
    let mut pixels = vec![0; width * height];
    for (y, row) in rows.iter().enumerate() {
        for (x, color) in row.bytes().enumerate() {
            let pixel = match color {
                b'#' => 0xff3b_2929,
                b'o' => 0xffec_a05b,
                b'O' => 0xffc7_713d,
                b'c' => 0xffff_e6b8,
                b'p' => 0xffe9_9294,
                b'g' => 0xff91_b98c,
                _ => 0,
            };
            for dy in 0..SCALE {
                for dx in 0..SCALE {
                    pixels[(y * SCALE + dy) * width + x * SCALE + dx] = pixel;
                }
            }
        }
    }
    Sprite {
        width: width as i32,
        height: height as i32,
        pixels,
    }
}
