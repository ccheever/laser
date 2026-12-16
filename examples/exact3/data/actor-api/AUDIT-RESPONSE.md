# Audit response: data/actor-api

Answers `AUDIT.md` of 2026-12-15 (auditor: claude-opus-5-5, audited revision
`549c1a092f`, compiler 91ed8193). Verdict was VERIFIED WITH GAPS. Every
change below is under `examples/exact3/data/actor-api/` (and the shared
driver in `../../explore/oracle/`). No K implementation file changed; no
finding showed K answering differently from Rust.

Compiler for every result below: `$K_PIN` = 3214567e (update 7), crates
merged from `origin/port/exact3` at 03cc742837. Rust: rustc 1.100.1.

## Findings

| Finding | What changed | Check that now covers it |
|---|---|---|
| M8: vendored base `text.lsrk:57` UTF-8 lead bound `lead>244` to `lead>245`, refused only by the generated comparison | 16 new vectors `test_actor_utf8_lead_0` to `_15` (`oracle/main.rs`, `utf8_vectors`): every lead byte 0 to 255 followed by 19 tails (none, valid and invalid continuations, overlong and surrogate second bytes, truncations), through `wire_valid` at offset 0 and at offset 1, expected value from Rust `std::str::from_utf8`. 9,728 comparisons. | Rung 2 and the Pilot, without the generated comparison. M8 fails `test_actor_utf8_lead_15` (byte 0xF5). |
| M9: vendored wire `budget.lsrk:5` `remaining*64` to `remaining*%64` | The mutant is the same program: the line runs only under `remaining<=0x3ffffffffffffff` (2^58-1), so the product is at most 2^64-64 and never wraps. Recorded in `mutation-survivors.tsv`. New `test_actor_alloc_bound`: 168 calls of `wire_check(field: 3, …)` at remaining 0, 1, 2^58-2, 2^58-1, 2^58, 2^58+1, u64::MAX/64 and u64::MAX, against seven limits and the values one below, at and one above each cap, each compared with Rust `DecodeBudget::check_alloc` (engine/wire budget.rs, `remaining.saturating_mul(64)`). This holds the guard on each side; it cannot refuse M9 itself. | `test_actor_alloc_bound`; `mutation-survivors.tsv`. |
| M10: base `text.lsrk:62` continuation loop `1..<count` to `1..<count-1` | Covered by the same lead-byte vectors: a bad last continuation (for example `e2 80 41`, `f1 80 80 41`) is invalid in Rust. | M10 fails `test_actor_utf8_lead_12` to `_15`. |
| Rung 3, lane mutants and the wasm32 arm not reproduced by the auditor | Rerun on 3214567e; see the counts at the end of this file. | `./check.sh` |
| R13 (coordinator): refresh a stale vendored base copy | `vendor/base/text.lsrk` equals `base/snapshot/007/text.lsrk` byte for byte, the newest snapshot. `$KPORT/STALE-BASE.tsv` does not list this directory. The vendor gate checks every run. | The `vendor` group of the check. |

## The remaining survivors (STEER step 2)

`kmutate FILE.lsrk --root . --run <mutation-pilot>` once for each of the four
implementation files. The prescribed sample (`--seed 1 --max 40`, repeated by
`oracle/audit_mutations.py`) refused 160 of 160, equal to the committed
`oracle/kmutate.tsv`. A wider sample (`--seed 2`, up to 150 per file):

| File | Faults tried | Survived at start | Survived now |
|---|---|---|---|
| door.lsrk | 150 | 23 | 1 (166, recorded as the same program) |
| strict.lsrk | 150 | 3 | 0 |
| errors.lsrk | 128 (all) | 0 | 0 |
| predicate.lsrk | 98 (all) | 0 | 0 |

"At start" is revision 4c02a76333; door.lsrk was sampled again at
c6b7f28847, the others at 9c83b0856a.

Vectors added (each a trace of the Rust `ActorDoor`, replayed against K):

- `audit_paths`: six streams then snapshots; partitions that share a prefix
  with the door's; cursor keys of equal length and keys that are prefixes of
  one another, also under a one-cursor cap; deltas with exactly one of grant,
  correlation or epoch wrong; an unknown stream; a door at epoch u64::MAX
  signing out and retiring.
- `door_edges`: life changes on a stream that holds frames and on a stale
  epoch, a retired owner retired again, credit to a retired stream, and a
  reissue across a sign-out.
- Region guards on each side (`test_actor_region_bounds`,
  `test_actor_fence_bounds`, `test_actor_paused_space`), strict-begin
  presets and the default cursor cap, each from Rust.

Recorded as the same program: `door.lsrk 166` (refusal 36, "queued frames
must be resumed before active delivery"). No door operation leaves a stream
that is not paused but holds frames: Rust `set_owner_life` refuses Active
and HiddenKept while frames are held, Inactive and Retired clear them, a
failed resume sets HiddenPaused, reissue refuses while frames are held, and
sign-out and retire clear them (`rust/data/actor-api/src/lib.rs:445-633`).
Rust keeps the same unreachable check at `lib.rs:801`. [inferred from reading]

## Rules R9 to R13

- R9: each of the six K entries (`actor_strict`, `actor_door`,
  `actor_predicate`, `actor_reason`, `actor_budget_error`,
  `actor_transition`) is bypassed in turn; the comparison fails on each.
- R10: no serde derive in the adapter. Rust keeps typed values, the optional
  debug spelling of strings, the mutex and the caller's callbacks
  (`coverage.csv`).
- R11: a million generated inputs each for the door and `budget_utf8`.
- R12: refusals are compared as results, with their error fields.
- R13: as above.

## Checks on 3214567e

`./check.sh` from a `git archive` of c6b7f28847 (no lane path; tools and
trees from the environment), macOS arm64. Evidence: `evidence.json`.

| Stage | Result |
|---|---|
| Vendor gate | 4 wire files equal the published port; base `text.lsrk` equals snapshot 007 (and 005, 006) |
| Rust vectors regenerated, equal to `oracle/vectors.txt` | 65 cases, sha256 `22754a2b…` |
| Rung 1, `laser verify --lean` | 441 sites approved, 343 residual (440 / 344 on 91ed8193) |
| Rung 2, `laser test`, native-o3, ASan/UBSan, Pilot | 70 passed, 0 failed (65 vector groups and 5 vendored wire tests) |
| wasm32 (Node) | 70 passed |
| Hand-picked mutations | 27 of 27 refused |
| Comparison | 2 × 1,000,000 generated inputs equal (`reply_admission`, `budget_utf8`); 6 of 6 entry bypasses refused |
| Rung 3 | exact-data-actor-api 5/0; S4 consumer `s4_protocol_validate_scene` 4/0, and it refuses a relinked K fault |
| Cargo dependents | exact-engine-js-carrier 52 passed, 2 failed; exact-session-verify 114 passed, 6 failed, 16 ignored. The same failures occur on stock Rust, so the script exits 1 |
| `oracle/audit_mutations.py` (kmutate seed 1, 40 per file) | 160 of 160 refused, equal to `oracle/kmutate.tsv` |
