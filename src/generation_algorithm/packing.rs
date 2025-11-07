use crate::generator::GridGenerator;
use crate::grid::Grid;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::collections::HashSet;
use std::ops::Range;

struct Rectangle {
    width: usize,
    height: usize,
    x: usize,
    y: usize,
}

impl Rectangle {
    fn new(width: usize, height: usize) -> Self {
        Rectangle {
            width,
            height,
            x: 0,
            y: 0,
        }
    }

    fn intersects(&self, other: &Rectangle) -> bool {
        self.x < other.x + other.width
            && self.x + self.width > other.x
            && self.y < other.y + other.height
            && self.y + self.height > other.y
    }
}

pub struct BLGenerator {
    num_obstacles: usize,
    obstacle_width_range: Range<usize>,
    obstacle_height_range: Range<usize>,
}

impl BLGenerator {
    pub fn new(
        num_obstacles: usize,
        obstacle_width_range: Range<usize>,
        obstacle_height_range: Range<usize>,
    ) -> Self {
        BLGenerator {
            num_obstacles,
            obstacle_width_range,
            obstacle_height_range,
        }
    }
}

impl GridGenerator for BLGenerator {
    fn name(&self) -> String {
        format!(
            "bottomleft_n{}_ow[{}-{}]_oh[{}-{}]",
            self.num_obstacles,
            self.obstacle_width_range.start,
            self.obstacle_width_range.end,
            self.obstacle_height_range.start,
            self.obstacle_height_range.end,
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

        let mut rectangles: Vec<Rectangle> = Vec::new();

        for _ in 0..self.num_obstacles {
            // Generate also small rectangles, that will be ignored later
            let rect_width = rng.random_range(1..=self.obstacle_width_range.end);
            let rect_height = rng.random_range(1..=self.obstacle_height_range.end);

            let mut rectangle = Rectangle::new(rect_width, rect_height);

            'outer: for j in 0..height - rect_height + 1 {
                for i in 0..width - rect_width + 1 {
                    rectangle.x = i;
                    rectangle.y = j;

                    if rectangles.iter().all(|r| !r.intersects(&rectangle)) {
                        rectangles.push(rectangle);
                        break 'outer;
                    }
                }
            }
            // If no valid position was found, skip this rectangle
        }

        // Create obstacles from rectangles
        let mut obstacles = HashSet::new();
        for rect in rectangles {
            if self.obstacle_width_range.contains(&rect.width)
                && self.obstacle_height_range.contains(&rect.height)
            {
                // Shrink the rectangle by 1 in each direction
                for x in rect.x + 1..rect.x + rect.width {
                    for y in rect.y + 1..rect.y + rect.height {
                        obstacles.insert((x, y));
                    }
                }
            }
        }

        let grid = Grid::new(width, height, obstacles.into_iter().collect());

        Ok(grid)
    }
}
