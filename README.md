# mapf-instance-generator

Each generated instance includes a `.map`, a `.scen`, and a `.json` file.
Each scenario references its map by filename, relative to the scenario's
directory, so the dataset can be moved without changing the scenario.

## Reproducible instances for experiments

```sh
cargo run --locked -- -m random -k 10 --seed 42 --output-dir dataset/random-k10-seed42
```

By default, the generator creates one instance. Use `-n` to generate multiple
instances, numbered from `0000`. Without `--seed`, the generator picks a random
base seed and records it in the metadata. Without `--output-dir`, it uses
`dataset/<generator_name>`. The output directory must not exist, even if it is
the default path; choose a new directory when replaying or retrying a run.

The first instance is written as `0000.map`, `0000.scen`, and `0000.json`.
Benchmark readers should only consume instances with a published JSON file;
it is written after both input files. The v1 JSON contains:

- `schema_version` (`1`) and `instance_id` (an opaque, reproducible identifier
  independent of the output directory).
- `layout` (`packing`, `random`, `room`, or `structured`), `width`, `height`,
  `num_agents`, and `layout_options` (the effective layout parameters,
  including defaults). Ranges are objects with `start` and `end`: CLI ranges
  use an exclusive end, although packing also uses that value as an inclusive
  limit when sampling candidate rectangle sizes.
- `base_seed`, `map_seed`, and `agent_seed` (decimal strings preserving the full
  unsigned 64-bit values). The latter two identify the accepted attempt.
- `map` and `scenario` (filenames relative to the JSON). Each scenario row
  references the same map and represents one ordered start/goal pair; readers
  should preserve the row order.

Replay with the same generator build (including locked dependencies), layout
settings, grid dimensions, agent count, and base seed to reproduce all three
files. Seed derivation includes the agent count; changing it does not
intentionally reuse the same layout.
Disconnected maps and maps with too few free cells are skipped, up to 100
attempts per requested instance across the run.

Remove `--instance-with-metadata` (or its predecessor `--paired`) from scripts:
metadata is now always generated. Readers of older metadata should use
`instance_id` instead of `pair_id` for new outputs. `schema_version` remains `1`.

## Agent placement

The CLI generates distinct starts and distinct goals. In
`generate_random_start_goal`, `allow_duplicate_sg = false` disallows duplicates
within each set; `true` allows duplicates in both sets. Each agent's start and
goal remain different, and another agent's start may coincide with its goal.
If all free cells are used and the final remaining goal equals its agent's
start, two goal assignments are exchanged to avoid an endless retry.