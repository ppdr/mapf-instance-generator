use crate::grid::Grid;
use crate::instance::MAPFInstance;
use rand::SeedableRng;

pub trait GridGenerator {
    fn name(&self) -> String;
    fn generate(&self, width: usize, height: usize, seed: Option<u64>) -> Result<Grid, String>;
}

pub fn generate_random_start_goal(
    grid: &Grid,
    num_agents: usize,
    allow_duplicate_sg: bool,
) -> (Vec<(usize, usize)>, Vec<(usize, usize)>) {
    generate_random_start_goal_with_rng(grid, num_agents, allow_duplicate_sg, &mut rand::rng())
}

pub fn generate_random_start_goal_seeded(
    grid: &Grid,
    num_agents: usize,
    allow_duplicate_sg: bool,
    seed: u64,
) -> (Vec<(usize, usize)>, Vec<(usize, usize)>) {
    let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
    generate_random_start_goal_with_rng(grid, num_agents, allow_duplicate_sg, &mut rng)
}

fn generate_random_start_goal_with_rng<R: rand::Rng>(
    grid: &Grid,
    num_agents: usize,
    allow_duplicate_sg: bool,
    rng: &mut R,
) -> (Vec<(usize, usize)>, Vec<(usize, usize)>) {
    let mut starts = Vec::new();
    let mut goals = Vec::new();
    let free_cell_count = grid.width * grid.height - grid.obstacles.len();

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
        if !allow_duplicate_sg && goals.contains(&goal) {
            continue;
        }

        let i = goals.len();
        if starts[i] == goal {
            if !allow_duplicate_sg && goals.len() + 1 == free_cell_count && !goals.is_empty() {
                let previous_goal = goals[0];
                goals[0] = goal;
                goals.push(previous_goal);
            }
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn duplicate_starts_and_goals_are_disallowed() {
        let grid = Grid::new(3, 3, vec![(1, 1)]);
        for _ in 0..32 {
            let (starts, goals) = generate_random_start_goal(&grid, 8, false);
            assert_eq!(starts.len(), 8);
            assert_eq!(goals.len(), 8);
            assert_eq!(starts.iter().collect::<HashSet<_>>().len(), 8);
            assert_eq!(goals.iter().collect::<HashSet<_>>().len(), 8);
            for (start, goal) in starts.iter().zip(&goals) {
                assert_ne!(start, goal);
                assert!(!grid.obstacles.contains(start));
                assert!(!grid.obstacles.contains(goal));
            }
        }
    }

    #[test]
    fn seeded_start_goal_generation_is_reproducible() {
        let grid = Grid::new(8, 8, vec![(3, 3), (4, 4)]);
        let first = generate_random_start_goal_seeded(&grid, 10, false, 42);
        let second = generate_random_start_goal_seeded(&grid, 10, false, 42);
        assert_eq!(first, second);
    }

    #[test]
    fn duplicate_starts_and_goals_are_allowed() {
        let grid = Grid::new(2, 1, vec![]);
        let (starts, goals) = generate_random_start_goal(&grid, 3, true);
        assert_eq!(starts.len(), 3);
        assert_eq!(goals.len(), 3);
        assert!(starts.iter().collect::<HashSet<_>>().len() < starts.len());
        assert!(goals.iter().collect::<HashSet<_>>().len() < goals.len());
        for (start, goal) in starts.iter().zip(&goals) {
            assert_ne!(start, goal);
            assert!(start.0 < grid.width && start.1 < grid.height);
            assert!(goal.0 < grid.width && goal.1 < grid.height);
        }
    }
}
