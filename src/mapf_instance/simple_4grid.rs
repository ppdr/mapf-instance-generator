stuct Simple4Grid {
    pub width: usize,
    pub height: usize,
    pub obstacles: Vec<(usize, usize)>,
    pub starts: Vec<(usize, usize)>,
    pub goals: Vec<(usize, usize)>,
}

impl Simple4Grid {
    pub fn new(width: usize, height: usize, obstacles: Vec<(usize, usize)>, starts: Vec<(usize, usize)>, goals: Vec<(usize, usize)>) -> Self {
        Self {
            width,
            height,
            obstacles,
            starts,
            goals,
        }
    }

    fn validate(&self) -> Result<(), String> {
        if self.starts.len() != self.goals.len() {
            return Err("Number of starts must match number of goals".to_string());
        }
        for (x, y) in &self.obstacles {
            if *x >= self.width || *y >= self.height {
                return Err(format!("Obstacle out of bounds: ({}, {})", x, y));
            }
        }
        for (x, y) in &self.starts {
            if *x >= self.width || *y >= self.height {
                return Err(format!("Start out of bounds: ({}, {})", x, y));
            }
        }
        for (x, y) in &self.goals {
            if *x >= self.width || *y >= self.height {
                return Err(format!("Goal out of bounds: ({}, {})", x, y));
            }
        }
        Ok(())
    }
}