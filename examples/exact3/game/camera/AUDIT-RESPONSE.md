# Response to the audit of f871cbfb (verdict REFUTED)

Audit: `$LANE_ROOT/AUDIT.md`, compiler 2f0700f0, rustc 1.100.1.
This response: compiler 9d7587d8 (`$K_PIN`), rustc 1.100.1, Linux x86-64.
Every count below comes from the `evidence.json` committed with it, which
`./check.sh` regenerates. `@@FINAL@@` marks the commit and run that
produced them.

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

**Compiler update 4.** Merged; evidence names 9d7587d8. Lean approvals
rose with the larger program (see evidence).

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

`@@MUTATIONS@@`

## Coverage

`@@COVERAGE@@`
