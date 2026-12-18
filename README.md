# mapf-instance-generator

Generated `.map` and `.scen` files are saved together. Each scenario references
its map by filename, relative to the scenario's directory, so the dataset can
be moved without changing the scenario.

## Reproducible pairs for experiments

```sh
cargo run --locked -- --paired -m random -k 10 --seed 42 --output-dir dataset/random-k10-seed42
```

`--paired` generates exactly one pair and requires `--seed` and `--output-dir`.
The output directory must not exist; choose a new one when replaying a pair or
retrying after a write failure. Use `-n` without `--paired` for the existing
batch mode, which still writes only `.map` and `.scen` files.

The output is `0000.map`, `0000.scen`, and `0000.json`. Benchmark readers should
only consume pairs with a published `0000.json`; it is written after both
input files. The v1 JSON contains:

- `schema_version` (`1`) and `pair_id` (an opaque, reproducible identifier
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
files. Paired generation includes the agent count in the seed derivation;
changing it does not intentionally reuse the same layout. Disconnected maps
and maps with too few free cells are skipped, up to 100 attempts per pair.

## Agent placement

The CLI generates distinct starts and distinct goals. In
`generate_random_start_goal`, `allow_duplicate_sg = false` disallows duplicates
within each set; `true` allows duplicates in both sets. Each agent's start and
goal remain different, and another agent's start may coincide with its goal.
If all free cells are used and the final remaining goal equals its agent's
start, two goal assignments are exchanged to avoid an endless retry.