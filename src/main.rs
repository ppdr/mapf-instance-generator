pub mod generator;
pub mod grid;
pub mod instance;
pub mod generation_algorithm {
    pub mod random;
}

use generation_algorithm::random::RandomGenerator;
use grid::Grid;
use instance::MAPFInstance;

use crate::generator::MAPFInstanceGenerator;

fn main() {
    let generator = RandomGenerator::new(0.5);

    let mapf_instance = generator.generate(10, 10, 5, None);

    match mapf_instance {
        Ok(instance) => {
            instance.print();
        }
        Err(e) => {
            eprintln!("Error generating MAPF instance: {:?}", e);
        }
    }
}
