use crate::grid::Grid;
use crate::instance::MAPFInstance;
use rand::Rng;

pub trait GridGenerator {
    fn name(&self) -> String;
    fn generate(&self, width: usize, height: usize, seed: Option<u64>) -> Result<Grid, String>;
}

pub fn generate_random_start_goal(
    grid: &Grid,
    num_agents: usize,
    allow_duplicate_sg: bool,
) -> (Vec<(usize, usize)>, Vec<(usize, usize)>) {
    let mut rng = rand::rng();
    let mut starts = Vec::new();
    let mut goals = Vec::new();

    while starts.len() != num_agents {
        let start = (
            rng.random_range(0..grid.width),
            rng.random_range(0..grid.height),
        );

        if grid.obstacles.contains(&start) {
            continue;
        }
        if !allow_duplicate_sg && starts.contains(&start) {
            continue;
        }

        starts.push(start);
    }

    while goals.len() != num_agents {
        let goal = (
            rng.random_range(0..grid.width),
            rng.random_range(0..grid.height),
        );

        if grid.obstacles.contains(&goal) {
            continue;
        }
        if allow_duplicate_sg && goals.contains(&goal) {
            continue;
        }

        let i = goals.len();
        if starts[i] == goal {
            continue; // Ensure start and goal are not the same
        }
        goals.push(goal);
    }

    (starts, goals)
}

pub fn generate_mapf_instance(
    grid: Grid,
    num_agents: usize,
    allow_duplicate_sg: bool,
) -> Result<MAPFInstance, String> {
    let (starts, goals) = generate_random_start_goal(&grid, num_agents, allow_duplicate_sg);
    Ok(MAPFInstance::new(grid, starts, goals, true))
}
