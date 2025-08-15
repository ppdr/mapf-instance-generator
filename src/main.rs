pub mod generator;
pub mod grid;
pub mod instance;
pub mod generation_algorithm {
    pub mod packing;
    pub mod random;
}

use generation_algorithm::packing::UpLeftGenerator;
use generation_algorithm::random::RandomGenerator;

use crate::generator::MAPFInstanceGenerator;

fn main() {
    let generator = RandomGenerator::new(0.5);
    let generator = UpLeftGenerator::new(100, (3, 9), (3, 9));

    let mapf_instance = generator.generate(32, 32, 5, None);

    match mapf_instance {
        Ok(instance) => {
            instance.print();
        }
        Err(e) => {
            eprintln!("Error generating MAPF instance: {:?}", e);
        }
    }
}
