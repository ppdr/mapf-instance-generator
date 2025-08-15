use super::grid::Grid;

pub struct MAPFInstance {
    pub grid: Grid,
    pub starts: Vec<(usize, usize)>,
    pub goals: Vec<(usize, usize)>,
    pub num_agents: usize,
    independent_goals: bool,
}

impl MAPFInstance {
    pub fn new(
        grid: Grid,
        starts: Vec<(usize, usize)>,
        goals: Vec<(usize, usize)>,
        independent_goals: bool,
    ) -> Self {
        let num_agents = starts.len();
        MAPFInstance {
            grid,
            starts,
            goals,
            num_agents,
            independent_goals,
        }
    }

    pub fn print(&self) {
        self.grid.print();
        println!("Starts: {:?}", self.starts);
        println!("Goals: {:?}", self.goals);
        println!("Number of agents: {}", self.num_agents);
        println!("Independent goals: {}", self.independent_goals);
    }
}
