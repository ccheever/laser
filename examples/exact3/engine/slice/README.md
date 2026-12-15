# Engine slice

Interface plan at the Exact3 pin. See coverage.csv for the implemented subset.
The caller lends UTF-8 and output storage for a call. The engine owns its
capabilities, turns and publications. Only an ordinary return publishes a report.

| Rust | K boundary | Owner |
|---|---|---|
| Construction::{Source, Delivered} | slice_admit modes 1, 2 | K selects steps |
| Outcome (name, awaits, holds, fails, failed), wrong | slice_wrong, slice_message | K checks ordered failure pairs and writes diagnostics |
| Report.0, failures | slice_report | K numbers the admitted steps |
| run, run_for, run_presented, run_delivered | slice_next with construction, implementation and presentation options | K sequences requests, host supplies file and Engine completions |

Run `./check.sh` and `./check.sh bench` from here. Cargo needs the pinned
dependencies in scratch/cargo. The differential harness has 61 Rust lines
and the benchmark 44. The initial pass covers decision codes only.
