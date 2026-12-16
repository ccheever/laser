# Script decisions

Run `./check.sh` for fresh Rust witnesses, all three Laser arms, Wasm
and mutation checks. The parent gate installs the same adapters against
the live driver. `./check.sh k` needs no Rust source.

* `MutationClock::advance` calls `dt_mutation_clock` with the last published
  cursor and current request count. Status 1 requests TestClock, 0 ends
  the turn and 2 preserves pending work after the sixteenth response.
  A decreasing count resets the cursor without a synthetic advance.
* `delivered` maps to `dt_script_delivered`. The observation is a byte
  stream with exclusive line ends. A prefix cannot cross line boundaries.
* `state_holds` maps to `dt_script_holds`, using `dt_script_number` for
  both inclusive bounds. `delivered_kind` calls `dt_script_kind`.
* `launch::facts` uses `dt_launch_key`. The K index treats missing epoch
  or zone differently from an empty component, and selects cached results
  and errors by both component boundaries. The host owns the mutex and
  executes resolve on misses. Its Bun process, lossy errors and JSON
  decoding still run in Rust.

The port leaves Event rendering, scripted, test_case, undeliverable_kinds
assembly and the full expand loop with Rust. See the parent interface
table for the public inputs. The fixture supplies driver replies and a
deterministic resolver. The original methods and the adapters see the
same requests. No fixture determines a K decision.

The adapter occupies 73 Rust lines. The harness has 96 Rust, 111 Python,
50 replay K and 12 shell lines, plus 341 lines of shared runner, sweeps and reply controls.
