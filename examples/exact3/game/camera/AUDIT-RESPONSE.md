# Response to the audit of 912b4d553a (second refutation)

Audit: `$LANE_ROOT/AUDIT.md` (model astra, 2026-12-16), compiler 335a4d45.
This response: compiler 3214567e (`$K_PIN`, update 7), rustc 1.100.1,
Linux x86-64; `origin/port/exact3` merged. Counts are from the committed
`evidence.json`, made by `./check.sh` in a fresh `git clone` of
d53d17f8f0 with no lane variable set (exit 0). Every reproducer in the report is now a Rust-recorded
vector (`oracle/continuations.rs`) that the K replay runs on three builds
and wasm32, and that the adapter replays at rung 3.

The findings share one cause. A Rust panic keeps every field a rig
wrote before it; the adapter discarded K's state on a refusal, and K
wrote some fields in a different order from Rust. Both are changed:

- **Protocol.** On a refusal `cam_call` saves the state as K has written
  it, with the operation ended, and writes the refusal fields over the
  reply (words 183-189). The adapter commits that state for a rig
  operation, and the world and targets a step had sampled, and discards
  it for a builder, which Rust consumes. Before each host request that
  may panic (a child, a caller's callback) the adapter also keeps K's
  state with the operation ended, as Rust keeps what a wrapper wrote
  before calling its child.
- **Order.** K now writes what Rust writes before each refusal point and
  nothing after: Follow, Shake, Blend, Frame and Orbit take the pending
  cut where Rust takes it; Frame and Follow build and refuse the camera
  before recording focus, height, outside count or tracking; a Frame or
  Director projection is recorded only once it succeeds; a Shake step
  caches its trauma after the camera; Orbit records its arm after the
  camera; Director steps every child before it switches, as
  `step_inner` does; a child slot validates a projection before keeping
  it.
- **Generator.** `oracle/fuzz.rs` no longer ends a scenario at a panic:
  the same rig continues, so every later call compares what each side
  kept. It also uses views with an infinite shift and callers' rigs with
  invalid lenses. 200,000 scenarios (7,638,012 lines, 210,700 panics)
  were identical before the final changes; the check runs 20,000.

**Vendored game/math refreshed.** The game/math lane changed
`shader_fns.lsrk` and `shaders/definitions.lsrk` so that signed-zero
ties in `gm_min`/`gm_max` follow Rust's `f32::min`/`max` on the target.
The vendored copies again equal game/math's files; `join.sh` supplies the
target's tie rule as `game/math/build.sh --tie` does, and `safe_rect`
now passes its operands in Rust's order (`x.max(0.0)`). The generated
comparisons, vectors and 100,000 generator scenarios agree with Rust
afterwards. math.lsrk was swept again because of that edit.

### F1. Director projects the destination before the frozen source

`director.lsrk` now shifts and validates the frozen source in the
projection path before it asks for the destination (Rust's
`reframe_fixed` in `mixed`). Vector: the auditor's five-tick transition,
interrupted with choices 0, 1, 0 and projected at an infinite shift,
refuses `shift.x=inf` with no child request. It fails with the old
order.

### F2. A refused step loses progress Rust has already written

All five reproducers are vectors that continue on the same rig after
the refusal: the two-step Blend (the next step ends the transition and
shows B), the two-tick Director (live stays 1; the next step forwards
the destination), Follow (the next step has no cut), Frame (one target
read is kept) and Shake (the retry has no cut). Follow and Shake fail
with the old order; Blend, Director and Frame fail with the old adapter,
which discarded the state.

### F3. Orbit reads the pivot and aim before building its lens

A projection now validates `cam_lens(s.lens)` before it asks for the
pivot (`orbit.rs` builds `safe_lens` first). Vectors: a fresh Orbit at
an infinite shift with an ordinary aim, with an aim of NaN, and with a
despawned target all refuse `shift.x=inf`. They fail with the old order.

### F4. Interrupted blends overflow the adapter stack

`Machine::run` keeps its words on the heap, writes K's output into a
reused buffer and keeps the refusal path out of line; a child step runs
before its slot's K call, so each nesting level passes through one call
loop instead of two. `oracle/depth.rs` nests 1,024, 2,048, 4,096 and
8,192 interruptions on an 8 MiB thread and requires stock and adapter to
answer alike, with the adapter built as the stock crate is (Cargo's dev
profile, opt-level 1) and with `-O`. Measured limits on 8 MiB: stock
about 19,900, adapter about 12,600 (it aborted before 1,024 when
audited). The remaining gap is the adapter's frames; it is named in
`coverage.csv` for blend.rs.

### F5. Every caught refusal leaks

The adapter keeps each distinct text K renders once (codes, subjects,
argument-free templates: a finite set) and reuses it. `oracle/alloc.rs`
counts live heap bytes around 10,000 caught refusals of three kinds,
ordinary and typed, for stock and adapter; the check requires zero
growth in all twelve.

### Mutations

The ten K files this round edited (api, blend, codec, director,
follow, frame, math, orbit, rig, shake) were swept again on compiler
3214567e: every condition and arithmetic fault and 40 constants per
file, 1,712 faults (math.lsrk after the game/math refresh), through `oracle/mutant.sh` (which now also replays the refusal
continuations, the private tests, the unit tests and the continuing
generator). The other four files (config, message, refusal, script)
keep their recorded sweep from compiler 335a4d45. Every survivor
of both was then rerun against the final check: of the 2,688 faults on
record, 2,549 are refused or time out and 139 survive (136 distinct
changes), each with its reason in `mutation-survivors.tsv`;
`oracle/audit.py` accepts the per-file results (`oracle/mutations.tsv`).
Nine of the reasons rest on reachability rather than equality and say
so: six `cam_collect` overflow guards that need a host loan of 8 GiB or
more, two counter high words that change only after 2^32 reads or
steps, and one zero-sign case in Frame (line 43) that was argued, not
constructed.
New survivors became vectors or private tests where a change is
observable: the fit equality under FrameBreaksLimit, the shared
transition counters of a Director, the hook on the step that completes a
blend, and non-uniform scales across a transition's requests. 71 named
faults in `oracle/faults.py` are refused by the default check.

---

# Response to the audit of f871cbfb (verdict REFUTED)

Audit: `$LANE_ROOT/AUDIT.md`, compiler 2f0700f0, rustc 1.100.1.
This response: compiler 335a4d45 (`$K_PIN`, update 6; the work began on
9d7587d8 and updates 5 and 6 landed during it), rustc 1.100.1, Linux
x86-64. Every count below comes from the committed `evidence.json`, made
by `./check.sh` in a fresh `git clone` of ac2313d4f0 with no lane variable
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
