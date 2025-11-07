pub mod generator;
pub mod grid;
pub mod instance;
pub mod generation_algorithm {
    pub mod packing;
    pub mod random;
    pub mod room;
    pub mod structured;
}

use generation_algorithm::packing::BLGenerator;
use generation_algorithm::random::RandomGenerator;
use generation_algorithm::structured::StructuredGenerator;

use crate::generator::GridGenerator;

fn main() {
    let generator = RandomGenerator::new(0.2);
    // let generator = BLGenerator::new(100, 3..9, 3..9);
    // let generator = StructuredGenerator::new(3..9, 3..9, 2..3, 2..3, true);
    // let generator = generation_algorithm::room::RoomGenerator::new(4, 4, 1..3);

    println!("Using generator: {}", generator.name());

    for i in 0..5000 {
        let grid = generator.generate(32, 32, None);
        let grid = grid.unwrap();

        if !grid.is_connected() {
            println!("The grid is not fully connected.");
            continue;
        }

        let (starts, goals) = generator::generate_random_start_goal(&grid, 100, false);
        let instance = instance::MAPFInstance::new(grid, starts, goals, false);

        let dataset_dir = format!("dataset/{}", generator.name());
        let base_name = format!("{:04}", i);

        instance
            .save_instance_files(&dataset_dir, &base_name)
            .unwrap();
        println!("Generated instance {}", base_name);
    }
}
