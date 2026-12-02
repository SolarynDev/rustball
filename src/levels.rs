//! Procedural definitions for the 50 levels.
//!
//! Each level picks a shape (pattern), then fills it with brick types whose
//! mix gets tougher as the level number rises. Generation is deterministic.

pub const COLS: usize = 16;
pub const LEVEL_COUNT: usize = 50;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Normal,
    /// Takes this many hits.
    Tough(u8),
    /// Indestructible (except by explosions never; it is simply an obstacle).
    Steel,
    /// Destroys neighbouring bricks when broken.
    Explosive,
}

#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub kind: Kind,
    pub hue: f32,
}

pub struct LevelDef {
    pub name: &'static str,
    pub rows: usize,
    pub cells: Vec<Option<Cell>>,
    pub ball_speed: f32,
    pub paddle_w: f32,
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 40) as f32) / ((1u64 << 24) as f32)
    }
}

const NAMES: [&str; 20] = [
    "Warm Up",
    "Checkerboard",
    "Pinstripes",
    "Ziggurat",
    "Venetian Blinds",
    "Diamond Mine",
    "The Frame",
    "Crossfire",
    "Tidal Wave",
    "Hourglass",
    "Picket Fence",
    "Tiles",
    "Be Still My Heart",
    "Castle Siege",
    "Candy Stripes",
    "Chevrons",
    "Meteor Shower",
    "Twin Towers",
    "Pillars",
    "Down The Middle",
];

/// Order patterns are played in (first cycle starts gentle).
const ORDER: [usize; 20] = [
    0, 6, 1, 5, 2, 11, 12, 15, 3, 4, 9, 16, 10, 7, 8, 17, 13, 14, 18, 19,
];

/// 0 = empty, 1 = brick, 2 = forced steel.
fn present(p: usize, r: usize, c: usize, rows: usize, rng: &mut Rng) -> u8 {
    let (ri, ci) = (r as i32, c as i32);
    let (rf, cf, rowsf) = (r as f32, c as f32, rows as f32);
    let dx = (cf - 7.5).abs();
    let mid = (rowsf - 1.0) / 2.0;
    let yes = |b: bool| if b { 1 } else { 0 };
    match p {
        0 => 1,
        1 => yes((ri + ci) % 2 == 0),
        2 => yes(ci % 2 == 0),
        3 => yes(dx <= (rf + 0.5) * (8.0 / rowsf)),
        4 => yes(ri % 2 == 0),
        5 => yes(dx / 8.0 + (rf - mid).abs() / (rowsf / 2.0 + 0.5) <= 1.0),
        6 => {
            let ring = ri.min(ci).min(rows as i32 - 1 - ri).min(15 - ci);
            yes(ring % 2 == 0)
        }
        7 => {
            let a = (cf * rowsf / 16.0 - rf).abs() < 1.6;
            let b = ((15.0 - cf) * rowsf / 16.0 - rf).abs() < 1.6;
            yes(a || b)
        }
        8 => {
            let m = rowsf / 2.0 + (cf * 0.55).sin() * rowsf / 4.0;
            yes((rf - m).abs() < 2.0)
        }
        9 => yes(dx <= (rf - mid).abs() * (8.0 / (rowsf / 2.0)) + 1.0),
        10 => yes(ci % 4 != 3),
        11 => yes(((ri / 2) + (ci / 2)) % 2 == 0),
        12 => {
            let x = (cf - 7.5) / 8.0 * 1.3;
            let y = (1.0 - (rf + 0.5) / rowsf) * 2.5 - 1.15;
            let v = (x * x + y * y - 1.0).powi(3) - x * x * y.powi(3);
            yes(v <= 0.0)
        }
        13 => {
            // Castle: battlements on top, solid wall, gate at the bottom.
            let battlement = ri < 2 && ci % 4 < 2;
            let wall = ri >= 2;
            let gate = (6..=9).contains(&ci) && ri >= rows as i32 - 3;
            yes((battlement || wall) && !gate)
        }
        14 => yes((ri + ci) % 4 < 2),
        15 => yes((rf - dx * 0.7).rem_euclid(4.0) < 2.0),
        16 => yes(rng.next() < 0.6),
        17 => yes(!(5..=10).contains(&ci)),
        18 => {
            if ci % 3 == 0 && ri % 2 == 1 {
                2
            } else {
                1
            }
        }
        19 => {
            if ci == 7 || ci == 8 {
                0
            } else if (ci == 6 || ci == 9) && ri % 4 != 0 {
                2
            } else {
                1
            }
        }
        _ => 1,
    }
}

/// Build level `n` (0-based).
pub fn build(n: usize) -> LevelDef {
    let n = n.min(LEVEL_COUNT - 1);
    let pat = ORDER[(n + (n / 20) * 7) % 20];
    let rows = (7 + n / 4).min(16);
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15 ^ ((n as u64 + 1) * 0x1000_0001_B3));
    for _ in 0..8 {
        rng.next();
    }

    let d = n as f32;
    let steel_p = if n < 6 { 0.0 } else { (0.01 + (d - 6.0) * 0.0015).min(0.07) };
    let expl_p = if n < 2 { 0.0 } else { 0.04 };
    let t3_p = if n < 12 { 0.0 } else { ((d - 12.0) * 0.008).min(0.25) };
    let t2_p = if n < 3 { 0.0 } else { ((d - 3.0) * 0.012).min(0.45) };

    let mut cells = vec![None; rows * COLS];
    for r in 0..rows {
        let hue = (r as f32 * 0.065 + n as f32 * 0.07).rem_euclid(1.0);
        for c in 0..COLS {
            let p = present(pat, r, c, rows, &mut rng);
            if p == 0 {
                continue;
            }
            let x = rng.next();
            let kind = if p == 2 || x < steel_p {
                Kind::Steel
            } else if x < steel_p + expl_p {
                Kind::Explosive
            } else if x < steel_p + expl_p + t3_p {
                Kind::Tough(3)
            } else if x < steel_p + expl_p + t3_p + t2_p {
                Kind::Tough(2)
            } else {
                Kind::Normal
            };
            cells[r * COLS + c] = Some(Cell { kind, hue });
        }
    }

    // Guarantee at least one breakable brick.
    if !cells.iter().flatten().any(|c| c.kind != Kind::Steel) {
        cells[0] = Some(Cell { kind: Kind::Normal, hue: 0.0 });
    }

    LevelDef {
        name: NAMES[pat],
        rows,
        cells,
        ball_speed: 340.0 + d * 5.5,
        paddle_w: 124.0 - d * 0.45,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_levels_valid() {
        for n in 0..LEVEL_COUNT {
            let l = build(n);
            assert!(l.rows <= 16);
            let breakable = l.cells.iter().flatten().filter(|c| c.kind != Kind::Steel).count();
            assert!(breakable >= 8, "level {} has only {} breakable bricks", n + 1, breakable);
        }
    }

    #[test]
    fn difficulty_ramps() {
        assert!(build(49).ball_speed > build(0).ball_speed);
        let tough = |n| build(n).cells.iter().flatten().filter(|c| matches!(c.kind, Kind::Tough(_))).count();
        assert!(tough(40) > tough(1));
    }

    #[test]
    fn dump_levels() {
        for n in [0usize, 12, 24, 36, 49] {
            let l = build(n);
            println!("--- Level {} : {} ---", n + 1, l.name);
            for r in 0..l.rows {
                let s: String = (0..COLS)
                    .map(|c| match l.cells[r * COLS + c].map(|x| x.kind) {
                        None => '.',
                        Some(Kind::Normal) => '#',
                        Some(Kind::Tough(2)) => '2',
                        Some(Kind::Tough(_)) => '3',
                        Some(Kind::Steel) => 'S',
                        Some(Kind::Explosive) => '*',
                    })
                    .collect();
                println!("{s}");
            }
        }
    }
}
