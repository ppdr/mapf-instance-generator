use crate::generator::GridGenerator;
use crate::grid::Grid;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::ops::Range;

pub struct RoomGenerator {
    rows: usize,
    cols: usize,
    passage_per_room: Range<usize>,
}

impl RoomGenerator {
    pub fn new(rows: usize, cols: usize, passage_per_room: Range<usize>) -> Self {
        RoomGenerator {
            rows,
            cols,
            passage_per_room,
        }
    }

    fn divide_range(range: &Range<usize>, k: usize) -> Vec<Range<usize>> {
        assert!(k > 0);
        assert!(range.start < range.end);

        let mut ranges = vec![];

        let step = (range.end - range.start) / k;
        let surplus = (range.end - range.start) % k;

        let widths = (0..k)
            .map(|i| step + if i < surplus { 1 } else { 0 })
            .collect::<Vec<usize>>();

        // reverse widths
        // let widths = widths.into_iter().rev().collect::<Vec<usize>>();

        for i in 0..k {
            let start = widths.iter().take(i).sum::<usize>() + range.start;
            let end = start + widths[i];
            ranges.push(start..end);
        }

        ranges
    }
}

impl GridGenerator for RoomGenerator {
    fn name(&self) -> String {
        format!(
            "room_n[{}x{}]_p[{}-{}]",
            self.rows, self.cols, self.passage_per_room.start, self.passage_per_room.end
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

        let row_ranges = Self::divide_range(&(0..height), self.rows);
        let col_ranges = Self::divide_range(&(0..width), self.cols);

        let mut obstacles = Vec::new();

        for row_range in &row_ranges {
            for col_range in &col_ranges {
                let mut row_wall = vec![];
                let mut col_wall = vec![];

                // Add col wall
                for i in row_range.clone() {
                    let j = col_range.end - 1;
                    col_wall.push((i, j));
                }

                // Add row wall
                for j in col_range.clone() {
                    let i = row_range.end - 1;
                    row_wall.push((i, j));
                }

                // Create passages

                // For row wall
                let num_passages = rng.random_range(self.passage_per_room.clone());

                if num_passages > row_wall.len() - 1 {
                    return Err("Too many passages.".to_string());
                }

                let mut passages = vec![];
                while passages.len() < num_passages {
                    // Pick a obstacle to remove
                    let idx = rng.random_range(0..row_wall.len());
                    let passage = row_wall[idx];

                    if passage.0 == row_range.end - 1 && passage.1 == col_range.end - 1 {
                        // Corner, skip
                        continue;
                    }

                    if passages.contains(&passage) {
                        // Already removed, skip
                        continue;
                    }

                    passages.push(passage);
                }

                // Add remaining obstacles
                for obstacle in row_wall {
                    if !passages.contains(&obstacle) {
                        obstacles.push(obstacle);
                    }
                }

                // For col wall
                let num_passages = rng.random_range(self.passage_per_room.clone());
                if num_passages > col_wall.len() - 1 {
                    return Err("Too many passages.".to_string());
                }
                let mut passages = vec![];
                while passages.len() < num_passages {
                    // Pick a obstacle to remove
                    let idx = rng.random_range(0..col_wall.len());
                    let passage = col_wall[idx];

                    if passage.0 == row_range.end - 1 && passage.1 == col_range.end - 1 {
                        // Corner, skip
                        continue;
                    }
                    if passages.contains(&passage) {
                        // Already removed, skip
                        continue;
                    }
                    passages.push(passage);
                }
                // Add remaining obstacles
                for obstacle in col_wall {
                    if !passages.contains(&obstacle) {
                        obstacles.push(obstacle);
                    }
                }
            }
        }

        let grid = Grid::new(width, height, obstacles.into_iter().collect());

        Ok(grid)
    }
}
