use serde_json::Value;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("mapf-paired-{}-{nonce}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        if let Err(err) = fs::remove_dir_all(&self.0) {
            eprintln!(
                "Could not remove test directory {}: {err}",
                self.0.display()
            );
        }
    }
}

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mapf-instance-generator"))
        .args(args)
        .arg("--output-dir")
        .arg(dir)
        .output()
        .unwrap()
}

fn assert_success(output: Output) {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn random_pair(dir: &Path, agents: &str) -> Output {
    run(
        dir,
        &[
            "--paired",
            "-m",
            "random",
            "-w",
            "16",
            "-h",
            "12",
            "-k",
            agents,
            "-d",
            "0.15",
            "--seed",
            "18446744073709551615",
        ],
    )
}

fn read_metadata(dir: &Path) -> Value {
    serde_json::from_slice(&fs::read(dir.join("0000.json")).unwrap()).unwrap()
}

#[test]
fn paired_output_is_reproducible_and_references_the_corresponding_map() {
    let root = TestDir::new();
    let first = root.0.join("one");
    let replay = root.0.join("nested").join("replay");
    let different_k = root.0.join("different-k");
    assert_success(random_pair(&first, "10"));
    assert_success(random_pair(&replay, "10"));
    assert_success(random_pair(&different_k, "11"));

    for name in ["0000.map", "0000.scen", "0000.json"] {
        assert_eq!(
            fs::read(first.join(name)).unwrap(),
            fs::read(replay.join(name)).unwrap(),
            "{name}"
        );
    }

    let metadata = read_metadata(&first);
    assert_eq!(metadata["schema_version"], 1);
    assert_eq!(metadata["layout"], "random");
    assert_eq!(metadata["layout_options"]["density"], 0.15);
    assert_eq!(metadata["num_agents"], 10);
    assert_eq!(metadata["base_seed"], u64::MAX.to_string());
    let map_seed = metadata["map_seed"]
        .as_str()
        .unwrap()
        .parse::<u64>()
        .unwrap();
    let agent_seed = metadata["agent_seed"]
        .as_str()
        .unwrap()
        .parse::<u64>()
        .unwrap();
    assert_ne!(map_seed, agent_seed);
    let changed = read_metadata(&different_k);
    assert_eq!(changed["num_agents"], 11);
    assert_ne!(metadata["map_seed"], changed["map_seed"]);
    assert_ne!(metadata["pair_id"], changed["pair_id"]);

    let map_name = metadata["map"].as_str().unwrap();
    let scen_name = metadata["scenario"].as_str().unwrap();
    assert_eq!(map_name, "0000.map");
    assert_eq!(scen_name, "0000.scen");
    let map = fs::read_to_string(first.join(map_name)).unwrap();
    let scenario = fs::read_to_string(first.join(scen_name)).unwrap();
    let mut map_lines = map.lines();
    let width = metadata["width"].as_u64().unwrap() as usize;
    let height = metadata["height"].as_u64().unwrap() as usize;
    assert_eq!((width, height), (16, 12));
    assert_eq!(map_lines.next(), Some("type octile"));
    assert_eq!(map_lines.next(), Some("height 12"));
    assert_eq!(map_lines.next(), Some("width 16"));
    assert_eq!(map_lines.next(), Some("map"));
    let cells = map_lines.map(str::as_bytes).collect::<Vec<_>>();
    assert_eq!(cells.len(), height);
    assert!(cells.iter().all(|row| row.len() == width));
    assert!(cells.iter().any(|row| row.contains(&b'@')));

    let mut scenario_lines = scenario.lines();
    assert_eq!(scenario_lines.next(), Some("version 1"));
    let mut starts = HashSet::new();
    let mut goals = HashSet::new();
    for row in scenario_lines {
        let fields = row.split('\t').collect::<Vec<_>>();
        assert_eq!(fields.len(), 9);
        assert_eq!(&fields[1..4], &[map_name, "16", "12"]);
        let coordinate = |i: usize| {
            let x = fields[i].parse::<usize>().unwrap();
            let y = fields[i + 1].parse::<usize>().unwrap();
            assert_eq!(cells[y][x], b'.');
            (x, y)
        };
        let start = coordinate(4);
        let goal = coordinate(6);
        assert_ne!(start, goal);
        assert!(starts.insert(start));
        assert!(goals.insert(goal));
    }
    assert_eq!((starts.len(), goals.len()), (10, 10));
}

#[test]
fn paired_output_does_not_overwrite_an_existing_directory() {
    let root = TestDir::new();
    let dir = root.0.join("pair");
    assert_success(random_pair(&dir, "10"));
    let names = ["0000.map", "0000.scen", "0000.json"];
    let snapshot = names.map(|name| fs::read(dir.join(name)).unwrap());
    let output = random_pair(&dir, "11");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Cannot create new paired output"));
    assert_eq!(
        snapshot,
        names.map(|name| fs::read(dir.join(name)).unwrap())
    );
}

#[test]
fn paired_generation_terminates_when_no_map_can_fit_all_agents() {
    let root = TestDir::new();
    let dir = root.0.join("no-capacity");
    let output = run(
        &dir,
        &[
            "--paired", "-m", "random", "-w", "3", "-h", "1", "-k", "3", "-d", "0.5", "--seed",
            "42",
        ],
    );
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("too few free cells"));
    assert!(String::from_utf8_lossy(&output.stderr).contains("after 100 attempts"));
    assert!(!dir.exists());
}

#[test]
fn batch_mode_still_generates_numbered_map_and_scenario_files_only() {
    let root = TestDir::new();
    assert_success(run(
        &root.0,
        &[
            "-n", "2", "-m", "random", "-w", "4", "-h", "3", "-k", "2", "-d", "0", "--seed", "42",
        ],
    ));
    assert_eq!(fs::read_dir(&root.0).unwrap().count(), 4);
    for stem in ["0000", "0001"] {
        let map = format!("{stem}.map");
        assert!(root.0.join(&map).is_file());
        let scen = fs::read_to_string(root.0.join(format!("{stem}.scen"))).unwrap();
        assert_eq!(scen.lines().count(), 3);
        assert!(
            scen.lines()
                .skip(1)
                .all(|line| line.contains(&format!("\t{map}\t")))
        );
    }
}
