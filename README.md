# mapf-instance-generator

Generated `.map` and `.scen` files are saved together. Each scenario references
its map by filename, relative to the scenario's directory, so the dataset can
be moved without changing the scenario.

The CLI generates distinct starts and distinct goals. In
`generate_random_start_goal`, `allow_duplicate_sg = false` disallows duplicates
within each set; `true` allows duplicates in both sets. Each agent's start and
goal remain different, and another agent's start may coincide with its goal.
If all free cells are used and the final remaining goal equals its agent's
start, two goal assignments are exchanged to avoid an endless retry.