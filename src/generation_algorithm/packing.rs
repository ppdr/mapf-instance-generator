use crate::generator::{
    MAPFInstanceGenerator, MAPFInstanceGeneratorError, generate_random_start_goal,
};
use crate::grid::Grid;
use crate::instance::MAPFInstance;
use rand::Rng;
use rand::prelude::*;
use std::collections::HashSet;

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

    fn contains(&self, point: (usize, usize)) -> bool {
        point.0 >= self.x
            && point.0 < self.x + self.width
            && point.1 >= self.y
            && point.1 < self.y + self.height
    }

    fn intersects(&self, other: &Rectangle) -> bool {
        self.x < other.x + other.width
            && self.x + self.width > other.x
            && self.y < other.y + other.height
            && self.y + self.height > other.y
    }
}

pub struct UpLeftGenerator {
    num_obstacles: usize,
    width_range: (usize, usize),
    height_range: (usize, usize),
}

impl UpLeftGenerator {
    pub fn new(
        num_obstacles: usize,
        width_range: (usize, usize),
        height_range: (usize, usize),
    ) -> Self {
        UpLeftGenerator {
            num_obstacles,
            width_range,
            height_range,
        }
    }
}

impl MAPFInstanceGenerator for UpLeftGenerator {
    fn generate(
        &self,
        width: usize,
        height: usize,
        num_agents: usize,
        seed: Option<u64>,
    ) -> Result<MAPFInstance, MAPFInstanceGeneratorError> {
        if width == 0 || height == 0 || num_agents == 0 {
            return Err(MAPFInstanceGeneratorError::InvalidParameters(
                "Width, height, and number of agents must be greater than zero.".to_string(),
            ));
        }

        let mut rng = rand::rng();

        let mut rectangles: Vec<Rectangle> = Vec::new();

        for _ in 0..self.num_obstacles {
            // Generate also small rectangles, that will be ignored later
            let rect_width = rng.random_range(1..=self.width_range.1);
            let rect_height = rng.random_range(1..=self.height_range.1);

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
            if rect.width < self.width_range.0 || rect.height < self.height_range.0 {
                continue; // Skip small rectangles
            }

            // Shrink the rectangle by 1 in each direction
            for x in rect.x + 1..rect.x + rect.width {
                for y in rect.y + 1..rect.y + rect.height {
                    obstacles.insert((x, y));
                }
            }
        }

        let grid = Grid::new(width, height, obstacles.into_iter().collect());
        let (starts, goals) = generate_random_start_goal(&grid, num_agents, false);

        Ok(MAPFInstance::new(grid, starts, goals, false))
    }
}
