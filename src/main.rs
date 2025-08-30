pub mod generator;
pub mod grid;
pub mod instance;
pub mod generation_algorithm {
    pub mod packing;
    pub mod random;
    pub mod structured;
}

use generation_algorithm::packing::BLGenerator;
use generation_algorithm::random::RandomGenerator;
use generation_algorithm::structured::StructuredGenerator;

use crate::generator::GridGenerator;

fn main() {
    let generator = RandomGenerator::new(0.5);
    let generator = BLGenerator::new(100, 3..9, 3..9);
    let generator = StructuredGenerator::new(3..9, 3..9, 2..3, 2..3, true);

    let grid = generator.generate(32, 32, None);
    let grid = grid.unwrap();

    if !grid.is_connected() {
        println!("The grid is not fully connected.");
        return;
    }

    let (starts, goals) = generator::generate_random_start_goal(&grid, 10, false);
    let instance = instance::MAPFInstance::new(grid, starts, goals, false);

    instance.print();
    println!("Successfully generated an instance:");
}
