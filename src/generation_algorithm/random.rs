use crate::generator::{
    MAPFInstanceGenerator, MAPFInstanceGeneratorError, generate_random_start_goal,
};
use crate::grid::Grid;
use crate::instance::MAPFInstance;
use rand::Rng;
use rand::prelude::*;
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

impl MAPFInstanceGenerator for RandomGenerator {
    fn generate(
        &self,
        width: usize,
        height: usize,
        num_agents: usize,
        seed: Option<u64>,
    ) -> Result<MAPFInstance, MAPFInstanceGeneratorError> {
        // Random generation logic here

        let num_obstacles = ((width * height) as f32 * self.obstacle_density) as usize;

        let mut rng = rand::rng();

        let obstacles: HashSet<(usize, usize)> = (0..num_obstacles)
            .map(|_| (rng.random_range(0..width), rng.random_range(0..height)))
            .collect();

        let grid = Grid::new(width, height, obstacles.into_iter().collect());

        let (starts, goals) =
            generate_random_start_goal(&grid, num_agents, self.allow_duplicate_sg);

        Ok(MAPFInstance::new(grid, starts, goals, true))
    }
}
