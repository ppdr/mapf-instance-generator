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

    pub fn save_map_file(&self, path: &str) -> Result<(), String> {
        self.grid.save_to_file(path)
    }

    pub fn save_scen_file(&self, path: &str, map_path: &str) -> Result<(), String> {
        use std::fs::File;
        use std::io::Write;

        let mut file = File::create(path).map_err(|e| e.to_string())?;

        writeln!(file, "version 1").map_err(|e| e.to_string())?;
        for i in 0..self.num_agents {
            writeln!(
                file,
                "0\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t0",
                map_path,
                self.grid.width,
                self.grid.height,
                self.starts[i].0,
                self.starts[i].1,
                self.goals[i].0,
                self.goals[i].1
            )
            .map_err(|e| e.to_string())?;
        }

        Ok(())
    }
}
