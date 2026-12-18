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
        let map_basename = format!("{}.map", base_name);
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
                map_basename,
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn scenario_map_reference_is_relative_and_survives_directory_move() {
        let unique_id = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "mapf-map-reference-{}-{}",
            std::process::id(),
            unique_id
        ));
        let dataset = root.join("dataset").join("nested");
        let instance = MAPFInstance::new(
            Grid::new(3, 2, vec![(1, 1)]),
            vec![(0, 0), (2, 0)],
            vec![(2, 1), (0, 1)],
            false,
        );
        instance
            .save_instance_files(dataset.to_str().unwrap(), "0000")
            .unwrap();

        let moved = root.join("moved");
        std::fs::rename(&dataset, &moved).unwrap();
        let scenario = std::fs::read_to_string(moved.join("0000.scen")).unwrap();
        let map = std::fs::read_to_string(moved.join("0000.map")).unwrap();
        let references = scenario
            .lines()
            .skip(1)
            .map(|line| {
                let fields = line.split_whitespace().collect::<Vec<_>>();
                let referenced_map = std::fs::read_to_string(moved.join(fields[1]));
                (fields, referenced_map)
            })
            .collect::<Vec<_>>();
        std::fs::remove_dir_all(&root).unwrap();

        assert_eq!(references.len(), 2);
        let expected_rows = [
            ["0", "0000.map", "3", "2", "0", "0", "2", "1", "0"],
            ["0", "0000.map", "3", "2", "2", "0", "0", "1", "0"],
        ];
        for ((fields, referenced_map), expected) in references.into_iter().zip(expected_rows) {
            assert_eq!(fields, expected);
            assert_eq!(referenced_map.unwrap(), map);
        }
        assert!(map.contains("height 2\nwidth 3\n"));
    }
}
