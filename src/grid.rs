pub struct Grid {
    pub width: usize,
    pub height: usize,
    pub obstacles: Vec<(usize, usize)>,
}

impl Grid {
    pub fn new(width: usize, height: usize, obstacles: Vec<(usize, usize)>) -> Self {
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
}
