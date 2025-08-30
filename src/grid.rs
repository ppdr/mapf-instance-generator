use std::collections::HashSet;

#[derive(PartialEq, Eq)]
pub struct Grid {
    pub width: usize,
    pub height: usize,
    pub obstacles: HashSet<(usize, usize)>,
}

impl Grid {
    pub fn new(width: usize, height: usize, obstacles: Vec<(usize, usize)>) -> Self {
        let obstacles: HashSet<(usize, usize)> = obstacles
            .into_iter()
            .filter(|&(x, y)| x < width && y < height)
            .collect();

        Grid {
            width,
            height,
            obstacles,
        }
    }

    pub fn print(&self) {
        for y in 0..self.height {
            for x in 0..self.width {
                if self.obstacles.contains(&(x, y)) {
                    print!("# ");
                } else {
                    print!(". ");
                }
            }
            println!();
        }
    }

    fn free_cells(&self) -> Vec<(usize, usize)> {
        let mut free_cells = Vec::new();
        for y in 0..self.height {
            for x in 0..self.width {
                if !self.obstacles.contains(&(x, y)) {
                    free_cells.push((x, y));
                }
            }
        }
        free_cells
    }

    pub fn is_connected(&self) -> bool {
        // スタックを使った深さ優先探索（DFS）で連結性をチェック
        let mut stack = Vec::new(); // スタック
        let mut visited = HashSet::new(); // 訪問済みセルのセット

        // 最初の空きセルを見つける
        let start = match self.free_cells().first() {
            Some(pos) => pos.clone(),
            None => return false, // 空きセルがない
        };

        // DFS開始
        stack.push(start);
        visited.insert(start);

        while let Some((x, y)) = stack.pop() {
            // 4方向の隣接セルをチェック
            let directions = [(0, 1), (1, 0), (0, -1), (-1, 0)];

            for (dx, dy) in directions {
                let new_x = x as isize + dx;
                let new_y = y as isize + dy;

                if new_x >= 0
                    && new_x < self.width as isize
                    && new_y >= 0
                    && new_y < self.height as isize
                {
                    let nx = new_x as usize;
                    let ny = new_y as usize;

                    if !visited.contains(&(nx, ny)) && !self.obstacles.contains(&(nx, ny)) {
                        visited.insert((nx, ny));
                        stack.push((nx, ny));
                    }
                }
            }
        }

        // 全ての空きセルに到達できたかチェック
        visited.len() == self.free_cells().len()
    }

    pub fn save_to_file(&self, path: &str) -> Result<(), String> {
        use std::fs::File;
        use std::io::Write;

        let mut file = File::create(path).map_err(|e| e.to_string())?;

        writeln!(file, "type octile").map_err(|e| e.to_string())?;
        writeln!(file, "height {}", self.height).map_err(|e| e.to_string())?;
        writeln!(file, "width {}", self.width).map_err(|e| e.to_string())?;
        writeln!(file, "map").map_err(|e| e.to_string())?;

        for y in 0..self.height {
            for x in 0..self.width {
                if self.obstacles.contains(&(x, y)) {
                    write!(file, "@").map_err(|e| e.to_string())?;
                } else {
                    write!(file, ".").map_err(|e| e.to_string())?;
                }
            }
            writeln!(file).map_err(|e| e.to_string())?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_connectivity() {
        // (0, 0) is unreachable
        let grid = Grid::new(5, 5, vec![(0, 1), (1, 0)]);
        assert_eq!(grid.is_connected(), false);

        // All cells are reachable
        let grid = Grid::new(5, 5, vec![(1, 1), (1, 2), (2, 1), (3, 3)]);
        assert_eq!(grid.is_connected(), true);

        // All cells are free
        let grid = Grid::new(5, 5, vec![]);
        assert_eq!(grid.is_connected(), true);

        // All cells are obstacles
        let grid = Grid::new(
            5,
            5,
            (0..5)
                .flat_map(|x| (0..5).map(move |y| (x, y)))
                .collect::<Vec<_>>(),
        );
        assert_eq!(grid.is_connected(), false);
    }
}
