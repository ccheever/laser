# Response to the audit of f871cbfb (verdict REFUTED)

Audit: `$LANE_ROOT/AUDIT.md`, compiler 2f0700f0, rustc 1.100.1.
This response: compiler 335a4d45 (`$K_PIN`, update 6; the work began on
9d7587d8 and updates 5 and 6 landed during it), rustc 1.100.1, Linux
x86-64. Every count below comes from the committed `evidence.json`, made
by `./check.sh` in a fresh `git clone` of 32b9eddac8 with no lane variable
set (exit 0).

## Findings

### F1. Refusal order in `Follow::step` (bounds NaN against an infinite shift)

K checked the bounds extents before the lens that Rust builds first.
`cam_follow` now validates the view-shifted lens (`cam_check_lens`) before
`cam_bad_axis`, as `Follow::clamp` calls `safe_lens` before `clamp_pos`.

Check: the auditor's input is a vector in `oracle/edges.rs` (`audit`, F1)
expecting `lens shift.x=inf`. It runs in the K replay on three builds and
wasm32, and through the adapter at rung 3. Named fault `order` (the old
order) is refused by `laser test`.

### F2. K panicked where Rust returns `Ok(Shot)` for a custom rig's invalid lens

Rust validates a lens only where it builds a camera (`Camera::new`,
`Lens::orthographic`, `with_shift`, `blend_camera`, `Framed::project`).
K validated every shot it forwarded. Now wrappers forward a child's shot
unvalidated (`cam_done` no longer validates, `cam_child` validates only
projections), leaf rigs validate what they build (`cam_publish`), and a
shaken camera, a fixed transition source and every interpolated camera are
validated where Rust builds them. `oracle/pack.rs` fills a `Lens` without
its validating builders.

Checks: vectors for the auditor's `Blend::of`, zero-trauma `Shake` and
`Director` inputs answering `Ok`, active shake and interpolation refusing,
and an invalid endpoint that a valid average would hide. Named faults
`forward` and `leaf_lens` are refused. A Director projected past the end
of its transition (`elapse_to`) extrapolates a negative height that Rust
refuses; that vector and fault `extrapolated` were added after the sweep.

### F3. `Director::step` under `DirectorSkipsInactive` blended a stale source

A skipped source now contributes the previously displayed camera, as
`director.rs` substitutes `Shot::new(last, false, false)`.

Check: the auditor's four-tick input is a vector; fault `inactive` is
refused.

### F4. Saturating `elapsed` was unguarded

Vectors step a `u32::MAX` blend at `elapsed` = MAX-2, MAX-1 and MAX, for
Blend and for Director. Fault `saturation` (the auditor's M7) is refused.

### F5. The bypass check could not fail on pure-Rust `look_rotation`

`oracle/bypass.py` no longer scrapes the adapter for FFI names. It holds
a fixed contract: the seven K exports, the seven step paths and the 33
other `cam_call` operations, 47 probes. `oracle/entry.rs` observes one
result per probe in isolation (panic payload type included). For each
probe the instrumented binding must be reached and its result must change
the observation. Evidence asserts the probe list.

Check: the auditor's B1 (no `cam_rect`), B2 (pure-Rust `look_rotation`)
and B3 (call and discard) were seeded into copies of the adapter
(`scratch/tools/bypass_try.py`, not committed) and all three fail: B2 with
`('K call absent', 'op-6')`, B1 and B3 at the baseline comparison.

## What the coordinator added

**Rust doing K's work.** `refusal.rs` is message templates and their
formatting, and the adapter held both. K now renders every panic text
(`message.lsrk`: templates, f32 Display through base 006 `base_display`,
f32 Debug, integers, lens Debug) and chooses the typed delivery arguments
(`cam_arguments`). The adapter raises the bytes or converts the argument
list to core's `Refusal`, leaking each delivered string once because
`Refusal` holds `&'static str`. Checks: every recorded Rust panic text is
rendered in the K replay on three builds and on wasm32; `oracle/text.rs`
compares five templates with `format!` on a million generated values;
stock and adapter built for typed delivery raise equal `Refusal` values
for every vector.

**The check fails when K is skipped (R9).** F5 above. All K work runs
through `cam_call`, `cam_rect`, `cam_collect`, `cam_pose`, `cam_refusal`,
`cam_message` and `cam_arguments`, each probed.

**Portability (R2) and committed K.** `check.sh` takes `LASER`,
`LASER_LEAN_CHECK`, `RUST_TREE`, `EXACT3_PIN`, `K_PIN`, `CARGO_TARGET_DIR`
and `LASER_CACHE_DIR` from the environment and names no lane or absolute
path. A fresh `git clone` ran the whole check with only `~/k-port/env.sh`
sourced (no lane variable set) and exited 0. `./check.sh build` needs no
Rust tree; all K, including the vendored base files, is committed.

**Base (R13).** `vendor/base/{fields,number}.lsrk` are base 006 unchanged.
`check.sh` runs `base/refresh.py vendor/base`, which fails on any edit.
STALE-BASE.tsv lists nothing for this directory.

**Compiler updates 4 to 6.** `origin/port/exact3` merged at 335a4d45;
evidence names 335a4d45. Lean approves 1,317 of 2,082 sites on each
target (765 residual checks stay).

**Line cap.** `oracle/edges.rs` grew to 1,736 lines, over the
repository's 1,500. It is split by responsibility into `oracle/edges.rs`
(original refusal-order and boundary cases, 922 lines),
`oracle/fixtures.rs` (custom test rigs), `oracle/audit.rs` (F1-F4 and the
wrapper-transition vectors) and `oracle/boundaries.rs` (sweep
boundaries). The regenerated vectors are byte-identical, and the clean
clone check above compiled the split programs against both subjects. No
other source file exceeds 1,300 lines (the next is `oracle/fuzz.rs`, 585).

## The check as it stands

| Stage | Count |
|---|---|
| Lean verify, native64 and wasm32 | 1,317 approved, 765 residual each |
| K replay on Native -O3, ASan/UBSan and Pilot | 80 tests |
| Rows replayed (rectangles, rig calls and completions) | 142 + 1,093 |
| wasm32 rows and texts | 1,235 rows, 325 texts |
| Digest checkpoints, native and wasm32 | 13, `0x3855fe3868e4e617` |
| Named faults refused by the K replay | 68 |
| Panic texts, typed refusals compared | 116, 96 |
| Camera and session tests through K | 147, 261 |
| Crate unit tests through K (dynamic) | 33 |
| Binary traces compared | 139 (23,680,612 bytes) |
| Generated comparisons | 2 x 1,262,144 geometry, 1,002,604 x 5 texts |
| Random rig trees, stock against K | 20,000 scenarios, 652,514 lines |
| Adapter bypass probes refused | 47 |

## Wrong results found while answering

A seeded generator of random rig trees (`oracle/fuzz.rs`, stock against
adapter, byte-for-byte transcripts) found results the fixed vectors had
missed. All of them need a seeded fault.

- Frame and Director adopted a projection at once; Rust keeps it outside
  the motion until the next step. Under `CutSkipsReset` and
  `CloneSharesMotion` the stepped camera was lost or leaked to a clone.
- The adapter built a retained inner Blend from the state before the
  shared-motion pull.

## Mutations

Every condition and arithmetic fault kmutate finds in each of the 14
implementation files, and 40 constants per file (seed 1): 2,603 faults
(`oracle/sweep.py`; `./check.sh audit` runs the same sweep). The first
pass, against the check of 4ca976d55, left 261 survivors. Each became a
vector (Rust-recorded, replayed in K), a private K test of a K-only
contract, a generator change, or a documented equivalence. Every
survivor was then rerun through `oracle/mutant.sh` against the final
check: 2,488 refused or timed out and 115 survive (111 distinct
changes), each with its reason in `mutation-survivors.tsv`. The per-fault
results are in `oracle/mutations.tsv`; `oracle/audit.py` accepts them.
Sixty-eight of the refusals are also named faults in `oracle/faults.py`,
which the default check runs. Survivors by file: api 6, blend 3, codec 5,
config 8, director 7, follow 4, frame 12, math 18, message 12, orbit 7,
refusal 6, rig 14, script 13, shake 0.

Two kinds of survivor are not strictly the same program, and are named
as such in their reasons: guards in `cam_collect` reachable only with a
host loan of 8 GiB or more, and the high words of two counters that
change only after 2^32 reads or steps. One Frame change (line 43) is
argued equal except for a zero sign that no generated case reaches.

## Coverage

All 26 rows: 9 source files complete at rung 3 (2,782 lines), 15 test
files replayed at rung 3 (7,442 lines), 2 examples complete at rung 2
(17 lines). The six rows the audit lowered (lib, math, follow, blend,
shake, director) are complete again: their findings are fixed and
covered, and their files have no undocumented survivor. Rust keeps only
what the adapter must: trait objects and callbacks the caller supplies,
world queries, the lent storage K sizes, and raising the refusal K
rendered.
