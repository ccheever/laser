# Response to the audit of store/faults (AUDIT.md, 2026-12-15)

Each finding, what changed, and the stage of `check.sh` that now holds it.
Counts are from the run recorded in `evidence.json`.

## 6. check.sh did not run from a clean clone (release/deps)

cargo 1.100.1 writes no `release/deps`. `oracle/linkargs.py` reads cargo's
`--message-format=json` output and writes the `-L` and `--extern` arguments
for the rlibs cargo reported (WORKAROUNDS R1). `check.sh`, `oracle/masks.sh`,
`oracle/limits_rust.sh` and the harvest link through that file, and bare
`rustc` builds turn off the reference profile's thin LTO. No script names a
lane or an absolute path; tools and trees come from `LASER`,
`LASER_LEAN_CHECK`, `RUST_TREE` (or `EXACT3_BASE`), `CARGO_TARGET_DIR` and
`LASER_CACHE_DIR`.

Check: the whole `check.sh`, recorded in `evidence.json`.

## 5. masks(32+) and states with a bound over u32::MAX panicked

`sf_masks` takes the sector count as u64 and computes what the release
Rust computes: the shift `1 << sectors` wraps its amount to `sectors & 31`,
the loop runs over at most 32 sectors, and `all ^ (one - 1)` becomes
`all & !(one - 1)` so the same masks come out for every count. `sf_snapshot`
and the crash search (`crash.lsrk`, `paths.lsrk`, `snapshot.lsrk`) take
`bound` and `samples` as u64, and the adapter passes them unnarrowed.

The `should_panic` tests are gone. `oracle/adapter/limits.rs` now holds
Rust's answers: `masks(32)` has 62 masks from 1 to 0x8000_0000, `masks(33)`
61, and 34 to 256 are sorted and nonempty; `states` with bounds u32::MAX,
2^32 and usize::MAX and samples 0, 1 and 3 return Rust's images and paths.
`oracle/limits_rust.sh` compiles the same tests against the original crate
first, so the expected values are Rust's, not K's ("3 limit tests matched
the original Rust"). `oracle/masks.rs` compares `sf_masks` with Rust for
0 to 40, 63, 64, 255 and 256 ("45 mask families matched").

Checks: `bash oracle/masks.sh`, `bash oracle/limits_rust.sh`, the adapter
run (`oracle/adapter/run.sh`, which includes `limits.rs`).

## 9. Two path faults passed every stage run

- `crash.lsrk:39` (`or` to `and`): `driver_tests.lsrk`
  `test_sf_resolve_and_anchors` resolves `"0:1,"` on a crash with one
  pending write and requires no image, as Rust answers; `limits.rs`
  `k_resolve_trailing_comma_and_anchor_order` checks the same through the
  adapter.
- `paths.lsrk:92` (`==` to `!=`): the same K test runs `states(17, 0, 1)`
  on a file created and removed without a flush and requires Rust's path
  `"1:"`; the Rust-checked adapter test also runs it after a flush and
  requires Rust's `"0:"` and `"-"`.

Both faults are rows of `oracle/driver.tsv`, which `oracle/driver.sh` seeds
into the driver test build; both are refused.

`kmutate` was then run on every implementation file with
`--run 'python3 oracle/regression.py'` (RUN_KMUTATE). `regression.py`
replays the committed Rust disk traces (`oracle/disk.bin.gz`) and native cut
streams (`oracle/cuts.bin.gz`) through the joined K, then runs the K tests and
the committed vectors (`oracle/vectors.lsrk.gz`), with no Rust tree. Each
survivor has a vector or test, or a line in `mutation-survivors.tsv`:

RUN_SURVIVORS

## 7. The committed evidence described another tree

`oracle/evidence.py` writes `evidence.json` in the crate directory with the
compiler commit, `rustc --version` and `cargo --version` as they ran, the
Exact3 pin, the host, and every stage's command, status and counts. The
committed file is the one the run wrote.

## What is still open

RUN_OPEN
