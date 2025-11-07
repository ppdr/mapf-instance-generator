pub mod generator;
pub mod grid;
pub mod instance;
pub mod generation_algorithm {
    pub mod packing;
    pub mod random;
    pub mod room;
    pub mod structured;
}

use crate::generator::GridGenerator;
use generation_algorithm::{
    packing::BLGenerator, random::RandomGenerator, room::RoomGenerator,
    structured::StructuredGenerator,
};

use clap::Parser;
use std::ops::Range;

fn parse_range(s: &str) -> Result<Range<usize>, String> {
    let parts: Vec<&str> = s.split("..").collect();
    if parts.len() != 2 {
        return Err("Range must be in format 'start..end'".to_string());
    }

    let start = parts[0]
        .parse::<usize>()
        .map_err(|_| "Invalid start value")?;
    let end = parts[1].parse::<usize>().map_err(|_| "Invalid end value")?;

    if start >= end {
        return Err("Start must be less than end")?;
    }

    Ok(start..end)
}

#[derive(Parser)]
struct Args {
    #[arg(
        short = 'n',
        long = "num_instances",
        help = "Number of instances to generate"
    )]
    instances: usize,

    #[arg(
        short = 'w',
        long = "width",
        default_value_t = 32,
        help = "Width of the grid"
    )]
    width: usize,

    #[arg(
        short = 'h',
        long = "height",
        default_value_t = 32,
        help = "Height of the grid"
    )]
    height: usize,

    #[arg(
        short = 'k',
        long = "num_agents",
        default_value_t = 10,
        help = "Number of agents"
    )]
    agents: usize,

    #[arg(
        short = 'm',
        long = "method",
        help = "Generation method (packing, random, room, structured)"
    )]
    method: String,

    #[arg(long = "ow", help = "Obstacle width (packing, structured)", value_parser = parse_range)]
    ow: Option<Range<usize>>,

    #[arg(long = "oh", help = "Obstacle height (packing, structured)", value_parser = parse_range)]
    oh: Option<Range<usize>>,

    #[arg(long = "row", help = "Number of rows (room, structured)")]
    rows: Option<usize>,

    #[arg(long = "col", help = "Number of columns (room, structured)")]
    cols: Option<usize>,

    #[arg(short = 'd', long = "density", help = "Obstacle density (random)")]
    density: Option<f32>,
}

fn main() {
    let args = Args::parse();

    let generator = match args.method.as_str() {
        "packing" => {
            let ow = args.ow.unwrap_or(5..8);
            let oh = args.oh.unwrap_or(5..8);
            Box::new(BLGenerator::new(20, ow, oh)) as Box<dyn GridGenerator>
        }
        "random" => {
            Box::new(RandomGenerator::new(args.density.unwrap_or(0.2))) as Box<dyn GridGenerator>
        }
        "room" => {
            let rows = args.rows.unwrap_or(4);
            let cols = args.cols.unwrap_or(4);
            Box::new(RoomGenerator::new(rows, cols, 1..3)) as Box<dyn GridGenerator>
        }
        "structured" => {
            let ow = args.ow.unwrap_or(5..8);
            let oh = args.oh.unwrap_or(5..8);
            Box::new(StructuredGenerator::new(ow, oh, 2..4, 2..4, true)) as Box<dyn GridGenerator>
        }
        _ => {
            panic!("Unknown generation method: {}", args.method);
        }
    };

    println!("Using generator: {}", generator.name());

    for i in 0..args.instances {
        let grid = generator.generate(args.width, args.height, None);
        let grid = grid.unwrap();

        if !grid.is_connected() {
            println!("The grid is not fully connected.");
            continue;
        }

        let (starts, goals) = generator::generate_random_start_goal(&grid, args.agents, false);
        let instance = instance::MAPFInstance::new(grid, starts, goals, false);

        let dataset_dir = format!("dataset/{}", generator.name());
        let base_name = format!("{:04}", i);

        instance
            .save_instance_files(&dataset_dir, &base_name)
            .unwrap();
        println!("Generated instance {}", base_name);
    }
}
