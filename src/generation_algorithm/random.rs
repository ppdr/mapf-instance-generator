use crate::generator::GridGenerator;
use crate::grid::Grid;
use rand::Rng;
use std::collections::HashSet;

pub struct RandomGenerator {
    obstacle_density: f32,
    allow_duplicate_sg: bool,
}

impl RandomGenerator {
    pub fn new(obstacle_density: f32) -> Self {
        RandomGenerator {
            obstacle_density,
            allow_duplicate_sg: false,
        }
    }

    pub fn allow_duplicate_sg(&mut self) {
        self.allow_duplicate_sg = true;
    }
}

impl GridGenerator for RandomGenerator {
    fn generate(&self, width: usize, height: usize, seed: Option<u64>) -> Result<Grid, String> {
        // Random generation logic here

        let num_obstacles = ((width * height) as f32 * self.obstacle_density) as usize;

        let mut rng = rand::rng();

        let obstacles: HashSet<(usize, usize)> = (0..num_obstacles)
            .map(|_| (rng.random_range(0..width), rng.random_range(0..height)))
            .collect();

        let grid = Grid::new(width, height, obstacles.into_iter().collect());

        Ok(grid)
    }
}
