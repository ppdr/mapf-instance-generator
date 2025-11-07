use super::grid::Grid;
use std::fs::File;
use std::io::Write;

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

    pub fn save_instance_files(&self, dir: &str, base_name: &str) -> Result<(), String> {
        // Create directory (including parent directories if needed)
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;

        let map_path = format!("{}/{}.map", dir, base_name);
        let scen_path = format!("{}/{}.scen", dir, base_name);

        // Save map file
        self.grid.save_to_file(map_path.as_str())?;

        // Save scen file
        let mut file = File::create(scen_path).map_err(|e| e.to_string())?;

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
