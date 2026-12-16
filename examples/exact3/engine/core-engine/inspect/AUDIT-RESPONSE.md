# Response to the audit of 2026-12-16 (verdict REFUTED)

The audit refuted the `complete` claim on `src/canonical.rs` because of F1,
and listed F2 to F4 as gaps. Each finding, what changed and the check that
now covers it. Counts are from the run recorded in [evidence.json](evidence.json)
(compiler `$K_PIN` 3214567e, rustc 1.100.1, Linux x86-64).

## F1. The adapted path panicked near 2^32 where Rust answers

Cause: `ce_canonical` took the URL and the plan fragment as K slices and
wrote the image into one destination slice. A K slice length is a u32, so
`url+fragment+75 >= 2^32` failed in the generated binding with
`OverflowTrap`, and the adapter unwrapped it.

Change ([canonical.lsrk](canonical.lsrk), [adapter](oracle/adapter/canonical.rs)):

- `ce_canonical` now takes the URL and fragment *lengths* as u64, writes
  only the engine frame (at most 75 bytes), and returns the image as five
  `CeInspectPart` rows (frame head, URL, frame middle, plan fragment, frame
  tail) with u64 offsets and counts. `result[0]` is the whole u64 length.
- The adapter allocates exactly `result[0]` bytes and `ce_inspect_chunk`
  (K) copies every part in 16 MiB pieces out of the owners' buffers. No
  loan passed to K exceeds one slice, so no image Rust can build is
  refused. The only limit is the host's own `isize::MAX`, passed as
  `limit`; past it K returns 3 and the adapter panics with
  `capacity overflow`, as Rust's `Vec` does.
- Every K replay now runs this same path: each image vector calls
  `ce_canonical`, then joins the five parts with `ce_inspect_chunk` and
  compares every byte (`oracle/replay.py`).

Checks:

- `oracle/large.rs` (stage `owners`, key `large_images`): six engines whose
  URL plus fragment straddle 2^32 (images of 4,294,967,290 to 4,294,967,362
  bytes), including the audit's input (URL `/`, 4,294,967,226-byte
  fragment, Rust image 4,294,967,291 bytes), against the unmodified
  `CoreEngine::canonical`. Every byte, count and tag agrees.
- `test_ce_inspect_canonical_parts` lays out a 4,294,967,291-byte and a
  4,294,967,372-byte image in K and checks every part and frame byte, and
  that `isize::MAX-74` of URL is refused at the 75-byte frame.
- `test_ce_inspect_canonical_refuse` puts each guard on both sides of its
  boundary (R5): short frame, result and parts loans; plan or work without
  a session; each of the three `limit` comparisons at the limit and one
  past it.

Found while fixing F1, same class (R12, "31 reviews" item 4): Rust starts
`work_items` at 1 and the plan adds to it; K used to add the 1 *after* the
plan counted from 0 and refused a count of `u64::MAX`. A plan count of
`usize::MAX` wraps to 0 in release Rust and panics with overflow checks;
K refused. Now K hands out the start (`ce_inspect_work_start`), the plan
counts on from it in the host's `usize`, and K returns the total
unchanged. `oracle/wrap.rs` (key `work_count_wrap`) compiles the comparison
with `-C overflow-checks=off` and `=on`: equal results with checks off,
both panic with checks on, for 8 engines each.

## F2. "Call K, drop the result, return `self.canonical()`" was accepted

Change: [oracle/canary.py](oracle/canary.py) instruments the generated
bindings so that one K entry at a time alters its answer while keeping its
success status: `ce_canonical` (a frame byte), `ce_inspect_plan_options`
(the request), `ce_inspect_chunk` (each copied piece) and
`ce_inspect_work_start` (the start count).

Checks:

- `canary.challenge` (key `altered_k_answers_followed`): for each altered
  entry, the shipped adapter must return exactly Rust's image with K's
  alteration applied, and the seeded adapter of the audit (call K, drop
  its `CanonicalCore`, return `self.canonical(options)`) must fail. All
  four entries refuse it.
- `bypass.py` (key `altered_images`): with each alteration, the adapted
  application capture (the three original development tests through the
  real engine) must change in at least one canonical result. An adapter
  that returned Rust's answer leaves the capture unchanged and fails.
- Skip controls for all four entries (`bypass_refused`).

## F3. Boundary vectors could not separate `acked` from `stamp`

Change: [oracle/boundary.rs](oracle/boundary.rs) adds four engines per
configuration (n = 32..35) with the stamp relation present and
`acked != stamp`, in both flight states. Eight new `image` vectors.

Checks: the audit's M11 (stamp byte written from `acked`) now fails the
cheap stage alone (`oracle/mutate.py canonical`, the image vectors through
wasm32) and the image suite of `check.sh`. The new `canonical.lsrk` sweep
(40 faults, `--fast` with the image vectors, whole stage with the 96 live
captures) refused 39; the survivor is recorded in
[mutation-survivors.tsv](mutation-survivors.tsv) with the reason it is the
same program.

## F4. Evidence and script gaps

- **Sweep pins** ([oracle/sweeps.py](oracle/sweeps.py)): each row of
  `oracle/mutation-pins.tsv` now carries `inputs`, a digest of the exact K
  program and tests each sweep stage ran (`oracle/mutate.py --emit`: the
  joined types, vendored and sibling K, the replayed vectors and test
  files), the wasm runner and the stage commands, beside the compiler and
  the file's sha256. `check.sh` recomputes every row and fails on a stale
  one (key `mutation_sweeps`). The two files whose sweep inputs changed
  (`canonical.lsrk`, and `development.lsrk`, whose sweep joins
  `canonical.lsrk`) were swept again; the other eleven files' sweep
  programs are byte-identical to the ones the earlier fingerprint covered
  and keep their results.
- **Evidence location**: `check.py` writes `evidence.json` under
  `$CARGO_TARGET_DIR/ce-inspect-check/` unless `CE_EVIDENCE` names a file,
  so a check never edits the tracked tree.
- **Exit status as a gate**: `check.sh` exits 0 only when every stage
  passes. A rung 3 suite that fails is rerun on the stock tree and
  accepted only when every test and compile error has the same outcome
  there (`stock_compared`); a test the adapter breaks, or one only the
  adapter passes, fails the check. Rung 3 is claimed only when every suite
  is clean (`rung3_clean`), which the stock crate's own failures prevent
  (see below).
- **Any checkout**: `check.sh` takes `RUST_TREE` (default `EXACT3_BASE`)
  and no lane path; no script it calls names a lane or absolute path. The
  committed K builds with no Rust tree (`./check.sh k`).

## Not seen by the reviewer: the whole check, from a clean clone

`./check.sh` ran unedited from a fresh clone of commit a8e7adcf45 with
`LANE_ROOT` unset and `RUST_TREE` defaulted to `EXACT3_BASE`, under load,
in 18 min, and exited 0. From its evidence.json:

- Lean approved 1,399 sites, 879 residual, on native64 and on wasm32.
- 13 sweep pins verified against their inputs: 497 of 517 faults refused,
  20 survivors each with a reason.
- 92 Rust-recorded vectors equal the committed ones. The K replay passed
  422 tests on each of native -O3, ASan/UBSan and Pilot, and 422 on
  wasm32. All 26 targeted faults were refused.
- 114 stock and 114 adapted observations agree, 27 ownership rows, 96
  canonical inputs. 1,000,000 generated inputs per parser entry and
  1,000,001 subjects. For both portable and native: 1,000,000 history and
  path pairs, 16,384 walks, 1,000,000 token and turn pairs, and 1,000,000
  canonical images.
- R9: 37 skip controls and 4 replacement controls refused. The 4 altered
  K answers were followed by the adapter (`canary`). In the application
  capture they changed 96, 72 and 96 canonical results, and the altered
  start count made K refuse (panic).
- R12: 6 images from 4,294,967,290 to 4,294,967,362 bytes agree with
  Rust. The work-count wrap agrees for 8 engines with overflow checks off
  and 8 with them on.
- Rung 3: the library and 19 other integration targets passed 254 tests
  (6 ignored). The dependent `exact-engine-origin-development` passed 5.
  Two suites fail exactly as the stock crate does: the `contract` target
  does not compile (`E0063`, missing `Links.clipboard` in a core-link
  fixture), and `exact_state` fails
  `closed_statics_and_thread_local_inventory_covers_five_crates`
  (`ACCOUNT_SOURCES` in core-link). Neither is in this group's files.
  `rung3_clean` is false, so `verified_rung` stays 2.

`npm run check` in the Laser checkout passed.

## Rows

`src/canonical.rs` returns to `complete` at rung 2. `development/mod.rs`
stays `partial` with its named remainder. `development/tests.rs` stays
`replayed`.
