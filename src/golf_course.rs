use rand::Rng;
use serde::{Serialize, Deserialize};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Terrain {
    Tee,      // Starting position
    Fairway,  // +1 distance bonus
    Rough,    // Normal terrain
    Sand,     // -1 distance penalty
    Water,    // Cannot land here
    Trees,    // Cannot land here
    Green,    // Near hole
    Hole,     // Target
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

impl Position {
    pub fn new(x: i32, y: i32) -> Self {
        Position { x, y }
    }

    pub fn distance_to(&self, other: &Position) -> f32 {
        let dx = (self.x - other.x) as f32;
        let dy = (self.y - other.y) as f32;
        (dx * dx + dy * dy).sqrt()
    }
}

pub struct Hole {
    pub number: i32,
    pub par: i32,
    pub grid: Vec<Vec<Terrain>>,  // [y][x] indexing - grid[row][col]
    pub tee_pos: Position,
    pub hole_pos: Position,
}

impl Hole {
    pub fn new(number: i32, par: i32, width: usize, height: usize) -> Self {
        let grid = vec![vec![Terrain::Rough; width]; height];
        Hole {
            number,
            par,
            grid,
            tee_pos: Position::new(width as i32 / 2, 2),
            hole_pos: Position::new(width as i32 / 2, height as i32 - 3),
        }
    }

    pub fn get_terrain(&self, pos: &Position) -> Option<Terrain> {
        if pos.y >= 0 && pos.y < self.grid.len() as i32
           && pos.x >= 0 && pos.x < self.grid[0].len() as i32 {
            Some(self.grid[pos.y as usize][pos.x as usize])
        } else {
            None
        }
    }

    pub fn set_terrain(&mut self, pos: &Position, terrain: Terrain) {
        if pos.y >= 0 && pos.y < self.grid.len() as i32
           && pos.x >= 0 && pos.x < self.grid[0].len() as i32 {
            self.grid[pos.y as usize][pos.x as usize] = terrain;
        }
    }

    pub fn width(&self) -> i32 {
        self.grid[0].len() as i32
    }

    pub fn height(&self) -> i32 {
        self.grid.len() as i32
    }
}

pub struct Course {
    pub holes: Vec<Hole>,
}

impl Course {
    pub fn new() -> Self {
        let mut holes = Vec::new();

        // Hole 1: Keep existing detailed hole
        holes.push(Self::create_hole_1());

        // Rotate through hole types for variety
        for i in 2..=18 {
            let hole_type = (i - 2) % 5;
            match hole_type {
                0 => holes.push(Self::create_straight_par3(i)),
                1 => holes.push(Self::create_dogleg_right(i)),
                2 => holes.push(Self::create_dogleg_left(i)),
                3 => holes.push(Self::create_island_green(i)),
                4 => holes.push(Self::create_s_curve(i)),
                _ => unreachable!(),
            }
        }

        Course { holes }
    }

    fn create_hole_1() -> Hole {
        let mut hole = Hole::new(1, 4, 20, 30);

        // Set tee and hole positions (inverted: hole at top, tee at bottom)
        hole.tee_pos = Position::new(10, 27);
        hole.hole_pos = Position::new(10, 2);

        // Fill entire grid with rough first
        for y in 0..30 {
            for x in 0..20 {
                hole.set_terrain(&Position::new(x, y), Terrain::Rough);
            }
        }

        // Create fairway down the middle
        for y in 2..28 {
            for x in 8..=12 {
                hole.set_terrain(&Position::new(x, y), Terrain::Fairway);
            }
        }

        // Create green area at top - expanded to 5x6
        for y in 1..=6 {
            for x in 8..=12 {
                hole.set_terrain(&Position::new(x, y), Terrain::Green);
            }
        }

        // Add sand bunkers near green (adjusted for larger green)
        for x in 6..=7 {
            for y in 5..=7 {
                hole.set_terrain(&Position::new(x, y), Terrain::Sand);
            }
        }
        for x in 13..=14 {
            for y in 5..=7 {
                hole.set_terrain(&Position::new(x, y), Terrain::Sand);
            }
        }

        // Add water hazard on left
        for y in 12..=15 {
            for x in 3..=5 {
                hole.set_terrain(&Position::new(x, y), Terrain::Water);
            }
        }

        // Add trees on edges - more frequent
        for y in 5..25 {
            if y % 2 == 0 {
                hole.set_terrain(&Position::new(0, y), Terrain::Trees);
                hole.set_terrain(&Position::new(1, y), Terrain::Trees);
                hole.set_terrain(&Position::new(18, y), Terrain::Trees);
                hole.set_terrain(&Position::new(19, y), Terrain::Trees);
            }
        }

        // Add some trees near the water hazard
        for y in 11..16 {
            hole.set_terrain(&Position::new(2, y), Terrain::Trees);
        }

        // Set tee
        let tee = hole.tee_pos;
        hole.set_terrain(&tee, Terrain::Tee);

        // Set hole
        let hole_pos = hole.hole_pos;
        hole.set_terrain(&hole_pos, Terrain::Hole);

        hole
    }

    fn create_straight_par3(number: i32) -> Hole {
        let mut hole = Hole::new(number, 3, 20, 30);
        hole.tee_pos = Position::new(10, 27);
        hole.hole_pos = Position::new(10, 7);

        // Fill with rough
        for y in 0..30 {
            for x in 0..20 {
                hole.set_terrain(&Position::new(x, y), Terrain::Rough);
            }
        }

        // Narrow fairway down middle
        for y in 10..28 {
            for x in 9..=11 {
                hole.set_terrain(&Position::new(x, y), Terrain::Fairway);
            }
        }

        // Green at top
        for y in 6..=9 {
            for x in 8..=12 {
                hole.set_terrain(&Position::new(x, y), Terrain::Green);
            }
        }

        // Trees blocking sides - IN THE WAY (more dense)
        for y in 12..24 {
            if y % 2 == 0 {
                // Left side trees - two columns
                for x in 5..=7 {
                    hole.set_terrain(&Position::new(x, y), Terrain::Trees);
                }
                // Right side trees - two columns
                for x in 13..=15 {
                    hole.set_terrain(&Position::new(x, y), Terrain::Trees);
                }
            }
        }

        // Add edge trees
        for y in 4..28 {
            if y % 3 == 0 {
                hole.set_terrain(&Position::new(0, y), Terrain::Trees);
                hole.set_terrain(&Position::new(1, y), Terrain::Trees);
                hole.set_terrain(&Position::new(18, y), Terrain::Trees);
                hole.set_terrain(&Position::new(19, y), Terrain::Trees);
            }
        }

        // Sand bunkers near green
        hole.set_terrain(&Position::new(7, 10), Terrain::Sand);
        hole.set_terrain(&Position::new(13, 10), Terrain::Sand);

        let tee = hole.tee_pos;
        let hole_pos = hole.hole_pos;
        hole.set_terrain(&tee, Terrain::Tee);
        hole.set_terrain(&hole_pos, Terrain::Hole);

        hole
    }

    fn create_dogleg_right(number: i32) -> Hole {
        let mut hole = Hole::new(number, 4, 20, 30);
        hole.tee_pos = Position::new(4, 27); // Left side bottom (inverted)
        hole.hole_pos = Position::new(15, 2); // Right side top (inverted)

        // Fill with rough
        for y in 0..30 {
            for x in 0..20 {
                hole.set_terrain(&Position::new(x, y), Terrain::Rough);
            }
        }

        // Green at top
        for y in 1..=4 {
            for x in 13..=17 {
                hole.set_terrain(&Position::new(x, y), Terrain::Green);
            }
        }

        // Horizontal fairway segment (green to bend)
        for y in 5..12 {
            for x in 13..=16 {
                hole.set_terrain(&Position::new(x, y), Terrain::Fairway);
            }
        }

        // Transitional fairway (the bend)
        for y in 11..=15 {
            let offset = 15 - y;
            for x in (3 + offset)..=(6 + offset * 2) {
                if x < 20 {
                    hole.set_terrain(&Position::new(x, y), Terrain::Fairway);
                }
            }
        }

        // Vertical fairway segment (bend to tee)
        for y in 15..28 {
            for x in 3..=6 {
                hole.set_terrain(&Position::new(x, y), Terrain::Fairway);
            }
        }

        // TREES BLOCKING THE SHORTCUT - denser
        for y in 10..20 {
            for x in 8..=12 {
                if y % 2 == 0 {
                    hole.set_terrain(&Position::new(x, y), Terrain::Trees);
                }
            }
        }

        // Water on inside of dogleg
        for y in 9..=13 {
            for x in 8..=10 {
                hole.set_terrain(&Position::new(x, y), Terrain::Water);
            }
        }

        // Trees along outer edges
        for y in 5..25 {
            if y % 2 == 0 {
                hole.set_terrain(&Position::new(0, y), Terrain::Trees);
                hole.set_terrain(&Position::new(19, y), Terrain::Trees);
            }
        }

        // Sand bunkers
        hole.set_terrain(&Position::new(12, 5), Terrain::Sand);
        hole.set_terrain(&Position::new(17, 5), Terrain::Sand);

        let tee = hole.tee_pos;
        let hole_pos = hole.hole_pos;
        hole.set_terrain(&tee, Terrain::Tee);
        hole.set_terrain(&hole_pos, Terrain::Hole);

        hole
    }

    fn create_dogleg_left(number: i32) -> Hole {
        // Mirror of dogleg right
        let mut hole = Hole::new(number, 4, 20, 30);
        hole.tee_pos = Position::new(15, 27); // Right side bottom (inverted)
        hole.hole_pos = Position::new(4, 2); // Left side top (inverted)

        // Fill with rough
        for y in 0..30 {
            for x in 0..20 {
                hole.set_terrain(&Position::new(x, y), Terrain::Rough);
            }
        }

        // Green at top
        for y in 1..=4 {
            for x in 2..=6 {
                hole.set_terrain(&Position::new(x, y), Terrain::Green);
            }
        }

        // Horizontal fairway segment (green to bend)
        for y in 5..12 {
            for x in 3..=6 {
                hole.set_terrain(&Position::new(x, y), Terrain::Fairway);
            }
        }

        // Transitional fairway (the bend) - mirrored
        for y in 11..=15 {
            let offset = 15 - y;
            for x in (16 - offset * 2)..=(16 - offset) {
                if x >= 0 {
                    hole.set_terrain(&Position::new(x, y), Terrain::Fairway);
                }
            }
        }

        // Vertical fairway segment (bend to tee)
        for y in 15..28 {
            for x in 13..=16 {
                hole.set_terrain(&Position::new(x, y), Terrain::Fairway);
            }
        }

        // TREES BLOCKING THE SHORTCUT - denser
        for y in 10..20 {
            for x in 7..=11 {
                if y % 2 == 0 {
                    hole.set_terrain(&Position::new(x, y), Terrain::Trees);
                }
            }
        }

        // Trees along outer edges
        for y in 5..25 {
            if y % 2 == 0 {
                hole.set_terrain(&Position::new(0, y), Terrain::Trees);
                hole.set_terrain(&Position::new(19, y), Terrain::Trees);
            }
        }

        // Sand bunkers on outside of turn
        for y in 11..=14 {
            for x in 17..=18 {
                hole.set_terrain(&Position::new(x, y), Terrain::Sand);
            }
        }

        // Sand bunkers near green
        hole.set_terrain(&Position::new(2, 5), Terrain::Sand);
        hole.set_terrain(&Position::new(7, 5), Terrain::Sand);

        let tee = hole.tee_pos;
        let hole_pos = hole.hole_pos;
        hole.set_terrain(&tee, Terrain::Tee);
        hole.set_terrain(&hole_pos, Terrain::Hole);

        hole
    }

    fn create_island_green(number: i32) -> Hole {
        let mut hole = Hole::new(number, 4, 20, 30);
        hole.tee_pos = Position::new(10, 27);
        hole.hole_pos = Position::new(10, 3);

        // Fill with rough
        for y in 0..30 {
            for x in 0..20 {
                hole.set_terrain(&Position::new(x, y), Terrain::Rough);
            }
        }

        // Water surrounding green
        for y in 1..=6 {
            for x in 6..=14 {
                hole.set_terrain(&Position::new(x, y), Terrain::Water);
            }
        }

        // Green island in water
        for y in 2..=5 {
            for x in 9..=11 {
                hole.set_terrain(&Position::new(x, y), Terrain::Green);
            }
        }

        // Straight fairway
        for y in 7..28 {
            for x in 8..=12 {
                hole.set_terrain(&Position::new(x, y), Terrain::Fairway);
            }
        }

        // Trees lining fairway - CLOSE IN (more trees)
        for y in 8..25 {
            if y % 2 == 0 {
                hole.set_terrain(&Position::new(5, y), Terrain::Trees);
                hole.set_terrain(&Position::new(6, y), Terrain::Trees);
                hole.set_terrain(&Position::new(7, y), Terrain::Trees);
                hole.set_terrain(&Position::new(13, y), Terrain::Trees);
                hole.set_terrain(&Position::new(14, y), Terrain::Trees);
                hole.set_terrain(&Position::new(15, y), Terrain::Trees);
            }
        }

        // Edge trees
        for y in 3..28 {
            if y % 3 == 0 {
                hole.set_terrain(&Position::new(0, y), Terrain::Trees);
                hole.set_terrain(&Position::new(1, y), Terrain::Trees);
                hole.set_terrain(&Position::new(18, y), Terrain::Trees);
                hole.set_terrain(&Position::new(19, y), Terrain::Trees);
            }
        }

        let tee = hole.tee_pos;
        let hole_pos = hole.hole_pos;
        hole.set_terrain(&tee, Terrain::Tee);
        hole.set_terrain(&hole_pos, Terrain::Hole);

        hole
    }

    fn create_s_curve(number: i32) -> Hole {
        let mut hole = Hole::new(number, 5, 20, 30);
        hole.tee_pos = Position::new(4, 27);
        hole.hole_pos = Position::new(15, 2);

        // Fill with rough
        for y in 0..30 {
            for x in 0..20 {
                hole.set_terrain(&Position::new(x, y), Terrain::Rough);
            }
        }

        // Green at top
        for y in 1..=4 {
            for x in 13..=17 {
                hole.set_terrain(&Position::new(x, y), Terrain::Green);
            }
        }

        // S-shaped fairway from bottom - curves right, then left
        // First curve (bottom to middle-right)
        for y in 18..28 {
            let x_offset = (27 - y) / 2;
            for x in (4 + x_offset)..=(7 + x_offset) {
                if x < 20 {
                    hole.set_terrain(&Position::new(x, y), Terrain::Fairway);
                }
            }
        }

        // Middle section
        for y in 15..18 {
            for x in 9..=12 {
                hole.set_terrain(&Position::new(x, y), Terrain::Fairway);
            }
        }

        // Second curve (middle to hole on right)
        for y in 5..15 {
            let x_offset = (14 - y) / 2;
            for x in (12 + x_offset)..=(15 + x_offset) {
                if x < 20 {
                    hole.set_terrain(&Position::new(x, y), Terrain::Fairway);
                }
            }
        }

        // Trees at curve points blocking shortcuts - denser
        // Block shortcut at first curve
        for y in 16..23 {
            for x in 10..=13 {
                if y % 2 == 1 {
                    hole.set_terrain(&Position::new(x, y), Terrain::Trees);
                }
            }
        }

        // Block shortcut at second curve
        for y in 7..14 {
            for x in 7..=10 {
                if y % 2 == 0 {
                    hole.set_terrain(&Position::new(x, y), Terrain::Trees);
                }
            }
        }

        // Edge trees
        for y in 4..28 {
            if y % 3 == 0 {
                hole.set_terrain(&Position::new(0, y), Terrain::Trees);
                hole.set_terrain(&Position::new(1, y), Terrain::Trees);
                hole.set_terrain(&Position::new(18, y), Terrain::Trees);
                hole.set_terrain(&Position::new(19, y), Terrain::Trees);
            }
        }

        // Water hazards on outside of curves
        for y in 20..25 {
            for x in 1..=2 {
                hole.set_terrain(&Position::new(x, y), Terrain::Water);
            }
        }

        let tee = hole.tee_pos;
        let hole_pos = hole.hole_pos;
        hole.set_terrain(&tee, Terrain::Tee);
        hole.set_terrain(&hole_pos, Terrain::Hole);

        hole
    }
}
