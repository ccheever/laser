# Response to the scene audits

Two reviewers judged the same tree: AUDIT.md (opus, Linux, `513a16a27`,
compiler `91ed8193`) and AUDIT-2.md (neon, macOS arm64, `f871cbfb9`,
compiler `2f0700f0`). Both refuted `receipt.rs`. This file lists each
finding, the change and the check that now covers it. The repair commits
are `35d7fbdf0` (rows lowered to partial), `9471cc6dc` (reproductions
before any fix), `ad2424cf8` (K and adapter fixes), `51a28703c` (offline
workspace, comparisons), `9fb987a26` (test repair, generated arenas,
rerun) and the commits after it (full mutation sweep, ledger, docs).

The rerun is on compiler `91ed8193` (`$K_PIN`), rustc 1.100.1 and Exact3
`fa6a2bcc`, after merging `origin/port/exact3`. `evidence.json` records
what ran.

## Finding 1 (both audits, critical): receipt diff traps or refuses on fragment DAGs

A fragment reached through several edges is visited once per path, as in
Rust. The adapter sized the operation, visit, priority, stack and consumed
loans from the arena's edge count, and `la_scene_store` wrote past the
operation loan (`BoundsTrap`) while the warm path refused (`scene storage
refused`). The number of paths grows exponentially with DAG depth, so no
fixed multiplier can work.

Change. K reserves room for one visit before it consumes a cursor
(`la_scene_reserve`, `receipt.lsrk`). With 25 state words the loans are
elastic: if one is short, `la_scene_poll` returns with state word 22 naming
the loan (high half) and the new length (low half, `la_scene_more`, doubling
and capped at u32::MAX words). Words 23 and 24 keep the charged visit and
the direct/chunked decision, so the adapter grows the loan and polls again
without charging the budget twice (`oracle/adapter/receipt.rs`). K decides
when and how much to grow; Rust only resizes the `Vec` it lends. The
22-word state keeps the fixed-loan protocol and refuses a full loan
through state 16, and `la_scene_emit` and the stack push now check their
capacity before writing, so a fixed loan refuses instead of trapping.

Checks.
* `oracle/audit.rs` modes `dag4` (a01, case 26), `dag2` (a02, 2,047 ops,
  budget 64), `dag7` (a03, case 30), `dag16` (a04, case 31b) and `chunked`
  run in stock Rust and through K. `audit.py` requires equal exit status,
  equal budget traces and byte-identical `to_bytes`. The reproduction
  commit `9471cc6dc` precedes the fix.
* Generated arenas (`audit.rs` `random`, `audit.py` `generated`): 2,000
  seeded rounds of trees and DAGs with reuse of any earlier fragment,
  32-child chunks shared with sparse replacements, repeated node keys and
  `i32::MIN`/`i32::MAX` offsets. Each round compares canonical bytes,
  `absolute_boxes`, a cold and a warm diff under random budgets (bytes and
  per-step spending), and `apply_receipt` onto the old fresh walk including
  the scene left after a panic. Stock and K print the same 2,000 lines:
  1,301,973 cold operations, 1,903 applied receipts, 97 apply panics, no
  diff panic. The digest is in `evidence.json` (`runtime.comparisons.random`).
* K tests `test_la_scene_request` (each loan's request word on both sides of
  its boundary and the u32 cap), `test_la_scene_reloan` (a growth request
  mid-visit resumes without a second charge; the request words are cleared
  by `new`), seeds `reloan` in `oracle/mutations.py`.

## Finding 2 (both audits): `la_interim_next` inverted range on a longer plan loan

Change. The run end comes from the next row only when that row exists
(`index < state[10]`, the edge count `n-1`), never from unused backing
(`interim.lsrk`).

Checks. `test_la_scene_plan_suffix` passes a 15-word plan for two rows,
writes a stray word into the unused suffix and requires the empty run 1..1;
seed `plan_suffix` restores the old condition and is refused.
`test_la_scene_plan_end` keeps the exact-length case.

## Finding 3 (both audits): unguarded behaviours M5, M8, N11

* M5 (`idx%32` to `idx%64` in `la_scene_advance`): `test_la_scene_odd_chunk`
  starts a shared-chunk comparison at child 31 so the skip at 32 is the
  first one taken; seed `odd_chunk`. `test_la_scene_skip_end` adds the case
  where the skip ends the list.
* M8 (edge-range refusal in `la_fresh_walk` dropped): `test_la_scene_walk_range`
  passes an edge loan one word short of the declared run and requires the
  refusal, then the exact length; seed `walk_range`.
* N11 (`w.pos>len` to `>=` in `la_scene_put`): `test_la_scene_exact_write`
  fills a two-byte loan exactly and then one past it; seed `exact_write`.

Beyond the auditors' samples, `./check.sh mutate` was run with every
possible fault of each implementation file (`SCENE_MUTATION_MAX`, see
"Mutation sweep" below). Each survivor has a test or a line in
`mutation-survivors.tsv`.

## Finding 4 (AUDIT.md, low): scene state after a panicking `apply_receipt`

Rust removes and edits in place before the `unwrap` that panics. K now
returns the count of the prefix it applied with the failure flag;
`la_apply_receipt` compacts that prefix and sets state word 3 before
returning 2, and the adapter writes the records back before it panics. The
root is published only on success, as in Rust.

Checks. `audit.rs` mode `unwind` catches the panic and compares root,
record count and both records with stock Rust. The 97 panicking rounds of
the generated arenas compare the whole scene left behind.
`test_la_scene_unwind_prefix` and seed `unwind_prefix` pin it in K.

## AUDIT-2 Finding 4 (portability, R2)

* ThinLTO: every Cargo build the check makes sets
  `CARGO_PROFILE_RELEASE_LTO=false` (`check.py`, `audit.py`), and the
  oracle callers are linked from `--message-format=json` artifacts (R1).
* Offline workspace: `oracle/offline.py` copies only the six members the
  suites need and installs `oracle/scene.lock`, a subset of the pinned
  `Cargo.lock` (checked by identity), so `exact-js-ibex` and its git
  dependency are never resolved.
* The wasm32 Rust overlay needs the `wasm32-unknown-unknown` standard
  library. Where it is missing the suite records `not_run` and the
  evidence omits the wasm commands; the K wasm32 build and the Node replay
  of 188 vectors run on every host.
* No lane path or absolute path is in `check.sh` or any script it calls;
  tools and trees come from `LASER`, `LASER_LEAN_CHECK`, `RUST_TREE` (or
  `EXACT3_BASE`), `CARGO_TARGET_DIR` and `LASER_CACHE_DIR`.
* Not run here: macOS arm64. This host is Linux x86-64.

## AUDIT-2 Finding 5 and AUDIT.md weak steps

* Vendored base: scene vendors nothing. The lead's
  `vendor/base/table.lsrk` equals snapshot 006; the check prints the
  comparison of every vendored base file in the crate (`vendor.check`).
* Trace-only skips: an early return at each of the 31 K entries is now
  seen by the caller itself, 26 as a failure and 5 as changed output; the
  check raises if a skip is visible only in the dispatch trace. The
  `deliver_shaping` skip returns `true` (accepted), which Rust never
  returns for a stale ticket.
* The mutation seeds run against the K tests only; the Rust overlay sees
  the unmodified library. The generated-arena differential and the
  `audit.rs` modes are where Rust and K meet on new inputs.
* `check.py` still writes `evidence.json` into the group directory only
  when absent, for the lead's scratch copies; a clean clone has the file.

## What Rust still owns

Unchanged and not claimed for K: `FragmentArena` storage, `retain` and
`release`, `intern_space`, allocation of every loan (K chooses the sizes),
the async `LayoutCheckpoints::advance` loop and the `Job` trait plumbing.
The canonical and diff adapters project every arena slot into the K loan
on each call, so setup is O(arena), not O(tree).
