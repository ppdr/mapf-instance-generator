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
use serde::Serialize;
use std::fs;
use std::io::{self, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};

const SEED_STRIDE: u64 = 0x9e3779b97f4a7c15;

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
#[command(disable_help_flag = true)]
struct Args {
    #[arg(long, action = clap::ArgAction::Help, help = "Print help")]
    help: Option<bool>,

    #[arg(
        short = 'n',
        long = "num_instances",
        required_unless_present = "paired",
        help = "Number of instances to generate"
    )]
    instances: Option<usize>,

    #[arg(
        long,
        conflicts_with = "instances",
        requires_all = ["seed", "output_dir"],
        help = "Generate one reproducible pair with JSON metadata in a new output directory"
    )]
    paired: bool,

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

    #[arg(
        long = "seed",
        help = "Base seed for reproducible map and agent generation"
    )]
    seed: Option<u64>,

    #[arg(
        long = "output-dir",
        help = "Output directory for generated .map and .scen files"
    )]
    output_dir: Option<PathBuf>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum LayoutOptions {
    Packing {
        num_obstacles: usize,
        obstacle_width: Range<usize>,
        obstacle_height: Range<usize>,
    },
    Random {
        density: f32,
    },
    Room {
        rows: usize,
        cols: usize,
        passages_per_room: Range<usize>,
    },
    Structured {
        obstacle_width: Range<usize>,
        obstacle_height: Range<usize>,
        aisle_width: Range<usize>,
        aisle_height: Range<usize>,
        aisle_strict: bool,
    },
}

impl LayoutOptions {
    fn from_args(args: &Args) -> io::Result<Self> {
        match args.method.as_str() {
            "packing" => Ok(Self::Packing {
                num_obstacles: 20,
                obstacle_width: args.ow.clone().unwrap_or(5..8),
                obstacle_height: args.oh.clone().unwrap_or(5..8),
            }),
            "random" => Ok(Self::Random {
                density: args.density.unwrap_or(0.2),
            }),
            "room" => Ok(Self::Room {
                rows: args.rows.unwrap_or(4),
                cols: args.cols.unwrap_or(4),
                passages_per_room: 1..3,
            }),
            "structured" => Ok(Self::Structured {
                obstacle_width: args.ow.clone().unwrap_or(5..8),
                obstacle_height: args.oh.clone().unwrap_or(5..8),
                aisle_width: 2..4,
                aisle_height: 2..4,
                aisle_strict: true,
            }),
            method => Err(invalid_input(format!(
                "Unknown generation method: {method}"
            ))),
        }
    }

    fn generator(&self) -> Box<dyn GridGenerator> {
        match self {
            Self::Packing {
                num_obstacles,
                obstacle_width,
                obstacle_height,
            } => Box::new(BLGenerator::new(
                *num_obstacles,
                obstacle_width.clone(),
                obstacle_height.clone(),
            )),
            Self::Random { density } => Box::new(RandomGenerator::new(*density)),
            Self::Room {
                rows,
                cols,
                passages_per_room,
            } => Box::new(RoomGenerator::new(*rows, *cols, passages_per_room.clone())),
            Self::Structured {
                obstacle_width,
                obstacle_height,
                aisle_width,
                aisle_height,
                aisle_strict,
            } => Box::new(StructuredGenerator::new(
                obstacle_width.clone(),
                obstacle_height.clone(),
                aisle_width.clone(),
                aisle_height.clone(),
                *aisle_strict,
            )),
        }
    }

    fn validate_paired(&self, args: &Args) -> io::Result<usize> {
        let cells = args
            .width
            .checked_mul(args.height)
            .ok_or_else(|| invalid_input("Grid area overflows usize"))?;
        if args.agents == 0 || cells < args.agents.max(2) {
            return Err(invalid_input(
                "Paired generation requires at least one agent and enough grid cells for distinct starts and goals",
            ));
        }
        match self {
            Self::Packing {
                obstacle_width,
                obstacle_height,
                ..
            } if obstacle_width.end > args.width || obstacle_height.end > args.height => Err(
                invalid_input("Packing obstacle range ends must fit within the grid"),
            ),
            Self::Random { density } if !(0.0..=1.0).contains(density) => {
                Err(invalid_input("Random obstacle density must be in [0, 1]"))
            }
            Self::Room { rows, cols, .. }
                if !(1..=args.height).contains(rows) || !(1..=args.width).contains(cols) =>
            {
                Err(invalid_input(
                    "Room row and column counts must fit within the grid",
                ))
            }
            Self::Structured {
                obstacle_width,
                obstacle_height,
                aisle_width,
                aisle_height,
                ..
            } if obstacle_width.end.checked_add(aisle_width.end).is_none()
                || obstacle_height.end.checked_add(aisle_height.end).is_none() =>
            {
                Err(invalid_input(
                    "Structured obstacle and aisle size overflows usize",
                ))
            }
            _ => Ok(cells),
        }
    }
}

#[derive(Serialize)]
struct PairMetadata<'a> {
    schema_version: u32,
    pair_id: String,
    layout: &'a str,
    layout_options: &'a LayoutOptions,
    width: usize,
    height: usize,
    num_agents: usize,
    base_seed: String,
    map_seed: String,
    agent_seed: String,
    map: String,
    scenario: String,
}

fn invalid_input(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

fn create_pair_dir(dir: &Path) -> io::Result<()> {
    if let Some(parent) = dir.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    fs::create_dir(dir).map_err(|err| {
        io::Error::new(
            err.kind(),
            format!(
                "Cannot create new paired output directory {}: {err}",
                dir.display()
            ),
        )
    })
}

fn save_pair_metadata(dir: &Path, base_name: &str, metadata: &PairMetadata<'_>) -> io::Result<()> {
    let temporary_path = dir.join(format!("{base_name}.json.tmp"));
    let mut file = fs::File::create(&temporary_path)?;
    serde_json::to_writer_pretty(&mut file, metadata)?;
    writeln!(file)?;
    fs::rename(temporary_path, dir.join(format!("{base_name}.json")))
}

fn main() -> io::Result<()> {
    let args = Args::parse();
    let options = LayoutOptions::from_args(&args)?;
    let paired_cells = if args.paired {
        Some(options.validate_paired(&args)?)
    } else {
        None
    };
    let generator = options.generator();
    let generator_name = generator.name();
    let base_seed = args.seed.unwrap_or_else(rand::random);
    let seed_origin = if args.paired {
        base_seed ^ (args.agents as u64).wrapping_mul(SEED_STRIDE)
    } else {
        base_seed
    };
    let instance_count = args.instances.unwrap_or(1);
    let output_dir = args
        .output_dir
        .unwrap_or_else(|| PathBuf::from(format!("dataset/{generator_name}")));
    println!(
        "Using generator: {}, seed: {}, output: {}",
        generator_name,
        base_seed,
        output_dir.display()
    );
    io::stdout().flush()?;

    let mut generated = 0;
    let mut attempts = 0;
    let max_attempts = instance_count.saturating_mul(100);
    while generated < instance_count && attempts < max_attempts {
        let map_seed = seed_origin.wrapping_add(attempts as u64);
        let agent_seed = map_seed.wrapping_add(SEED_STRIDE);
        attempts += 1;

        let grid = generator
            .generate(args.width, args.height, Some(map_seed))
            .map_err(io::Error::other)?;
        let rejection = if paired_cells
            .is_some_and(|cells| cells - grid.obstacles.len() < args.agents.max(2))
        {
            Some("map with too few free cells")
        } else if !grid.is_connected() {
            Some("disconnected map")
        } else {
            None
        };
        if let Some(reason) = rejection {
            println!("Rejected {reason} (attempt {attempts}, seed {map_seed}).");
            io::stdout().flush()?;
            continue;
        }

        let (starts, goals) =
            generator::generate_random_start_goal_seeded(&grid, args.agents, false, agent_seed);
        let instance = instance::MAPFInstance::new(grid, starts, goals, false);

        let base_name = format!("{:04}", generated);
        let output_path = output_dir
            .to_str()
            .ok_or_else(|| invalid_input("Invalid output path"))?;
        if args.paired {
            create_pair_dir(&output_dir)?;
        }

        instance
            .save_instance_files(output_path, &base_name)
            .map_err(io::Error::other)?;
        if args.paired {
            let (width, height, num_agents) = (args.width, args.height, args.agents);
            let layout = &args.method;
            save_pair_metadata(
                &output_dir,
                &base_name,
                &PairMetadata {
                    schema_version: 1,
                    pair_id: format!(
                        "v1:{layout}:{generator_name}:{width}x{height}:{num_agents}:{base_seed}:{map_seed}"
                    ),
                    layout,
                    layout_options: &options,
                    width,
                    height,
                    num_agents,
                    base_seed: base_seed.to_string(),
                    map_seed: map_seed.to_string(),
                    agent_seed: agent_seed.to_string(),
                    map: format!("{base_name}.map"),
                    scenario: format!("{base_name}.scen"),
                },
            )?;
        }
        generated += 1;
        println!(
            "Generated {}/{} instance {} (map_seed={}, agent_seed={})",
            generated, instance_count, base_name, map_seed, agent_seed
        );
        io::stdout().flush()?;
    }

    if generated != instance_count {
        return Err(io::Error::other(format!(
            "Generated {generated} of {instance_count} requested instances after {attempts} attempts"
        )));
    }

    Ok(())
}
