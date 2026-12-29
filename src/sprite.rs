pub struct Sprite {
    pub width: i32,
    pub height: i32,
    pub pixels: Vec<u32>,
}

pub fn landing() -> Sprite {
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
