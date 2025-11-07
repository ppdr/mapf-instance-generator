use crate::generator::GridGenerator;
use crate::grid::Grid;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::ops::Range;

pub struct StructuredGenerator {
    obstacle_width_range: Range<usize>,
    obstacle_height_range: Range<usize>,
    aisle_width_range: Range<usize>,
    aisle_height_range: Range<usize>,
    aisle_strict: bool,
}

impl StructuredGenerator {
    pub fn new(
        obstacle_width_range: Range<usize>,
        obstacle_height_range: Range<usize>,
        aisle_width_range: Range<usize>,
        aisle_height_range: Range<usize>,
        aisle_strict: bool,
    ) -> Self {
        StructuredGenerator {
            obstacle_width_range,
            obstacle_height_range,
            aisle_width_range,
            aisle_height_range,
            aisle_strict,
        }
    }
}

impl GridGenerator for StructuredGenerator {
    fn name(&self) -> String {
        format!(
            "grid_ow[{}-{}]_oh[{}-{}]_aw[{}-{}]_ah[{}-{}]",
            self.obstacle_width_range.start,
            self.obstacle_width_range.end,
            self.obstacle_height_range.start,
            self.obstacle_height_range.end,
            self.aisle_width_range.start,
            self.aisle_width_range.end,
            self.aisle_height_range.start,
            self.aisle_height_range.end
        )
    }

    fn generate(&self, width: usize, height: usize, seed: Option<u64>) -> Result<Grid, String> {
        if width == 0 || height == 0 {
            return Err("Width, height must be greater than zero.".to_string());
        }

        let mut rng: StdRng = match seed {
            Some(s) => StdRng::seed_from_u64(s),
            None => StdRng::from_os_rng(),
        };

        let obstacle_width = rng.random_range(self.obstacle_width_range.clone());
        let obstacle_height = rng.random_range(self.obstacle_height_range.clone());
        let aisle_width = rng.random_range(self.aisle_width_range.clone());
        let aisle_height = rng.random_range(self.aisle_height_range.clone());

        let (start_x, start_y) = match self.aisle_strict {
            true => (
                rng.random_range(0..=aisle_width),
                rng.random_range(0..=aisle_height),
            ),
            false => (
                rng.random_range(0..=obstacle_width),
                rng.random_range(0..=obstacle_height),
            ),
        };

        let mut obstacles = Vec::new();

        for x in (start_x..width).step_by(obstacle_width + aisle_width) {
            for y in (start_y..height).step_by(obstacle_height + aisle_height) {
                if !self.aisle_strict {
                    if x + obstacle_width > width || y + obstacle_height > height {
                        continue; // Skip if the obstacle would go out of bounds
                    }
                }

                // Place obstacle
                for xx in 0..obstacle_width {
                    for yy in 0..obstacle_height {
                        obstacles.push((x + xx, y + yy));
                    }
                }
            }
        }

        let grid = Grid::new(width, height, obstacles.into_iter().collect());

        Ok(grid)
    }
}
