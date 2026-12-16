# Response to the scene audits

## Third audit (AUDIT.md, opus, `31a620780c`, compiler `3214567e`)

The audit refuted `receipt.rs` (Finding 1) and found two check gaps
(Findings 2 and 3). Each is fixed below, with the input added to the
check first. The repair commits are `b14c9d62c` (no evidence written into
the source tree), `115ed4c73` (Finding 1), `23df33e4a` (Finding 3),
`89016ce30` (Finding 2), `3ad1956e6` (pending slot reuse), `c00f5e44d`
(hashed sweep tables), `32f7e4bc8` (seeded faults through the audit and
the suites) and `1cb8e6193` (canonical projection). The check reran on
the merge of `origin/port/exact3` at `31a620780c`, compiler `3214567e`.

### Finding 1: K refused a two-node diff next to 8.4 million live fragments

Reproduced first. `oracle/audit.rs` mode `ids` inserts 8,400,000 live
leaves of node index 255 and diffs a two-node tree, cold under
`Budget::new(64)` and warm `r → r`. On the unchanged lane, stock printed
`ops=2 len=205` and `ops=0 len=17` (4.6 s, 2.1 GB); the adapted crate
panicked on the zero page pool (7.7 s, 3.8 GB). The mode now runs in
every check.

Two causes, both fixed:

* The adapter lent every live arena fragment as rows. `wire::project`
  now lends only what the call can reach: for a diff, every fragment
  below the base, the root and each patch replacement. They are
  renumbered densely in arena order, so K's priority by ID is unchanged.
  A named ID that is not live gets a vacant row, so K still reports an
  unknown fragment. `published_child` and the interim liveness check
  project the one fragment. The walks project the walked tree and map
  K's positions back to arena IDs. Canonicalization had the same
  arena-wide projection and now lends only the root's tree (the `ids`
  mode compares its bytes, the fresh walk and the absolute boxes too).
* The page pool was sized up front by `la_scene_page_words` over those
  rows. The page meta and pool are now elastic loans, requests 6 and 7.
  Before each warm visit K reserves two page records and 1,024 pool words
  above the directory's top. This is the most one visit's two insertions
  can need: per insertion, a slot array of at most 256 words and a
  256-word directory chunk (`la_pg_preflight`). Every loan starts empty.
  `la_scene_page_words` and its untested guard (the five ledger rows) are
  gone.

After the fix the `ids` mode prints stock's lines from the adapted crate
in 2.7 s and 2.1 GB, like stock.

### Read, not run: loans above u32::MAX words go in parts

* **Operations** pass out in parts. State word 26 caps the operation
  window (the adapter passes u32::MAX). Past it K requests 8 with a
  count: the adapter appends that many operations to the receipt, and K
  writes the next ones from the start of the loan (word 25 counts those
  passed out). A kept receipt leaves the window. Half of the elastic
  replays use a six-operation window, so every one of those vectors
  passes out at least once. `test_la_scene_drain` compares a two-operation
  window with an unbounded one.
* **Pending visits** were one slot per unmatched visit, never reused.
  Under a DAG that can exceed what Rust's map of live pairs holds. Taken
  slots now head a free list (word 27), so the loan is bounded by live
  waiting visits, as in Rust (`test_la_scene_slot_reuse`).
* **Heap, stack and consumed nodes** still grow by doubling up to
  u32::MAX words. That is 2^32 heap entries, 2^31 frames of depth or
  2^32 consumed nodes, and Rust would hold 96, 32 and 32 GiB for the
  same. Rows and edges are one loan each: 26 words a fragment in the
  diffed trees (165,191,049 fragments) and 3 words an edge. These limits
  equal the K slice length, the binding's own. Lending them in parts
  would need a segmented loan of random-access words, which neither the
  K ABI nor the core owners provide. BLOCKERS.md records this, and the
  `receipt.rs` row names the limit.

### Finding 2: an adapter path that answered in Rust passed the audit

The audit build now guards every adapter entry a caller can reach. That
is 23 entries: each public function, public method and trait method in
`oracle/adapter/{canonical,canonical_bytes,interim,receipt}.rs`, plus
`Geometry::from`. Two checks use the guards:

* A call that returns or unwinds without one successful K call prints
  `MISS <entry>`, and any MISS fails the audit, in every mode.
* Every entry must be called somewhere in the audit.

For WORKAROUNDS R9 per entry, each entry also runs with every K answer
withheld while it is active (`SCENE_SKIP_ENTRY`), in the ok, unwind,
dag16 and chunked modes. Some output must change or a caller must fail.
All 23 are refused (19 caller failures, 4 changed outputs; the first mode
that differs is recorded). An adapter that calls K and returns the Rust
answer anyway would show no change and fail the check.

The F2 control (published_child answering an empty table without K) is
compiled from the adapted crate in every check and refused with
`MISS receipt::LayoutJob::published_child`.

The per-entry control does not substitute the stock Rust body. The
adapter replaces the types those bodies read (the diff job's fields,
`InterimJob`), so a stock body does not compile in the adapted crate.
Withholding K's answers per entry tests the same property: the entry's
result must come from K.

### Finding 3: the scene a panicking apply leaves lost an earlier Insert

Two inputs, both with an Insert of a new key before the failing edit:

* the auditor's case, `Update (2,0)`, `Insert (8,0)`, `Reorder (9,9)`;
* the same fault at the other return site, `Remove (1,0)`,
  `Insert (8,0)`, `Update (1,0)`.

Both were added to the runtime audit's unwind mode, which compares
against stock Rust built with unwinding. Stock leaves 3 and 2 records.
`test_la_scene_unwind_insert` pins those answers in K. Seeds 75 and 76
put X5 and its twin into `oracle/mutations.py`, and both are refused.
The harvest builds stock Rust with `panic = "abort"`, so it cannot record
a scene after a panic. The unwind answers therefore come from the audit's
stock caller.

### Seeded faults through the audit and the suites

`./check.sh seeded` seeds each of the 84 faults in `oracle/mutations.py`
into the production K. For each fault it rebuilds the audit's adapted
caller and runs the runtime audit, then runs both suites on the overlay.
The first failing stage ends the fault. Results: SEEDED_RESULTS.

### The remaining items

* `check.py` writes `evidence.json` only to the scratch directory.
* Mutation evidence names its hashes. `mutation-sweeps.tsv` holds one row
  per implementation file: the K file's sha256, and the sha256 of every
  input its sweep reads (the other scene K files, the joined shared and
  vendored K, the vectors, the K tests and the scripts), plus the
  compiler pin and the counts. `mutation-survivors.tsv` carries the same
  hashes on each survivor. The full check recomputes the hashes and
  fails on any difference; it does not rerun the sweep. The earlier
  2,960-fault sweep recorded no hashes and is not cited as evidence. The
  new sweep: SWEEP_RESULTS.

### WORKAROUNDS: what 31 reviews found most often

1. R9 per entry: 23 adapter entries, 23 refused (above).
2. R13: the check compares every vendored base file by content with the
   published snapshots and prints the ones it equals. All equal the
   newest (007).
3. R12, limits: loans grow by doubling and are capped at u32::MAX; the
   cap is never a power of two below it. The remaining limits are the
   binding's own, listed above.
4. Overflow settings: the scene's Rust files compute positions with
   `saturating_add`/`saturating_sub` and otherwise only index and count.
   No result depends on `overflow-checks`.
5. Float minimum and maximum: none in the scene's files.
6. Cached mutation results name their hashes (above).
7. Both stock suites pass on the pinned tree, so the overlay gate can
   pass.

## Earlier audits

Two reviewers judged the same tree: AUDIT.md (opus, Linux, `513a16a27`,
compiler `91ed8193`) and AUDIT-2.md (neon, macOS arm64, `f871cbfb9`,
compiler `2f0700f0`). Both refuted `receipt.rs`. This file lists each
finding, the change and the check that now covers it. The repair commits
are `35d7fbdf0` (rows lowered to partial), `9471cc6dc` (reproductions
before any fix), `ad2424cf8` (K and adapter fixes), `51a28703c` (offline
workspace, comparisons), `9fb987a26` (test repair, generated arenas,
rerun), `32bf4ffc0` and `0e141ae4c` (generated, walk, apply and geometry
vectors), `2f9fbc0d7` (elastic replay), `9f3b1fcc4` to `60feddac3`
(tests for mutation survivors) and `a3fd61e02` (ledger).

STEER asked for the rerun on compiler `91ed8193` (Update 5). Updates 6
(`335a4d45`) and 7 (`3214567e`) were installed while the repair ran, and
`$KPORT/compiler-pin` names `3214567e`. The final `./check.sh` ran on
`3214567e`, rustc 1.100.1 and Exact3 `fa6a2bcc`, after merging
`origin/port/exact3` at `03cc74283`. `evidence.json` records what ran.
The mutation sweep's first stage ran on the compiler installed at the
time (`335a4d45` by the tool timestamps). The final confirmation ran on
`3214567e`, before that merge.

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
  its boundary and the u32 cap), `test_la_scene_request_sizes` (the exact
  request from an empty loan for every loan and counter),
  `test_la_scene_reloan` (a growth request mid-visit resumes without a
  second charge; the request words are cleared by `new`), seeds `reloan`
  in `oracle/mutations.py`.
* Elastic replay (`la_scene_elastic_trace`, `oracle/replay.py`): each of
  the 152 stock diff vectors with at most 2,000 rows also runs through the
  25-word protocol from empty loans. K's requests are the only source of
  loan lengths. Budgets cycle through values including zero, and a cold diff also
  takes the direct path. The bytes must equal stock Rust's and, off the
  direct path, the units spent must equal the stock cost.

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

Beyond the auditors' samples, every kmutate fault of each implementation
file was tried (see "Mutation sweep" below). Each survivor has a test or a
line in `mutation-survivors.tsv`.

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
  of the 308 canonical, receipt and line vectors run on every host.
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

## Mutation sweep (STEER: kmutate on each implementation file)

All 2,960 kmutate faults of the five files were tried against the quick
subsets (seed 1, `SCENE_MUTATION_MAX` above the count): 2,507 refused, 8
timed out (600 s) and 445 survived. Each survivor was seeded again into a
copy running all 509 vectors, 152 elastic replays and every K test
(`oracle/confirm.py`), repeated after each batch of new tests; the last
pass ran at `60feddac3`. 74 keys (file, line, was, became) survive, out
of 412 surviving the quick subsets. Per file: canonical 7, canonical_bytes
6, interim 8, walk 4, receipt 49.

* 69 are equivalent. `mutation-survivors.tsv` gives the reason and, where
  the equivalence rests on a caller invariant, names it (patch tables come
  only from `la_scene_patch_table`, an absent option word is zero, interim
  rows install in reverse, a paired diff frame has equal parent keys).
* 5 change the u32 overflow guard of `la_scene_page_words`. Only a rows
  loan of more than 8.37 million rows reaches it, which no K test array
  can hold (1,048,576 elements). The adapter asserts the bound is nonzero.
  These are listed as not killed.

The tests added for the survivors are in `oracle/protocol.lsrk`: request
sizes, row words, heap order and mixed use, job words and the 24-word
state, patch table layout, absent live IDs, the page bound, loan edges,
patched diffs, the patched chunk skip, the step shortcut (each crafted
diff with and without a patch table that disables the shortcut), byte
size guards, short-loan patches, dirty walk loans, the geometry loan,
Replace keeping the ordinal, and a one-word canonical data loan. The
sweep counts and method are in research.md, "Audit repair on compilers
91ed8193 to 3214567e". `./check.sh mutate` reruns the same procedure; it was not rerun
in one piece after the last tests, as a full pass takes several hours on
this host.

## WORKAROUNDS R9 to R13

* R9. Every K entry is skipped in turn in the adapted crate; each skip is
  seen by the caller (26 failures, 5 changed outputs) and the check raises
  on a skip visible only in the dispatch trace.
* R10. No serde derive, socket, thread, clock or file call in
  `oracle/adapter`. Rust still owns what the section below names.
* R11. Scene reads no text and decodes no external bytes. The generated
  differential (2,000 rounds) and the 120 generated vectors are the
  randomised comparison.
* R12. Refusals and panics are compared: `audit.py` requires the same
  panic payload for invalid inputs, the unwind mode and the 97 panicking
  apply rounds compare the scene left behind, and every K loan refuses at
  its boundary without a trap (protocol.lsrk). The check derives its test
  counts from the run (`tests.count`, vector tags), not literals.
* R13. Scene vendors no base. The check prints the snapshot match of every
  vendored base file in the crate.

## What Rust still owns

Unchanged and not claimed for K: `FragmentArena` storage, `retain` and
`release`, `intern_space`, allocation of every loan (K chooses the sizes),
the async `LayoutCheckpoints::advance` loop and the `Job` trait plumbing.
Setup was O(arena) when these audits ran; since the third audit the
adapters lend only the trees a call reaches (see above).
