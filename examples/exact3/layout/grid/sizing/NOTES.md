## For the lead

No shared declaration change requested. Join SOURCES after unit types, unit lib,
shared grid declarations and tracks math and stages. Exclude owner.lsrk from ordinary joins.
The native session adapter is oracle/adapter/sizing.rs. It expects
generated bindings from the GdSizing owner under gd_sizing::host.

GdSzState wraps the exchange record in its axis field. Supply fresh
tracks, slots, items, baselines, flexes, candidates, plans and dirty arenas
per axis. During Initialize supply the track and cyclic flag from the
track producer and the coverage delta at s.first + s.index. A failed
resolution supplies a LaRefusal slot and refused=true; the draft stays
readable and the same line is requested again, as in Rust. Progress
payload 0xffffffff on refusal denotes allocation failure. Discard the
draft then.
The frame sets options before step zero, charges per step, adds
s.limit_steps to debug work and answers Collect with contributions.
The frame must retain the owner across yields and discard it on reset.
Contribution spans follow Rust: an empty span is filed in its own
length-0 group, which Rust visits after the singles, and a baseline
contribution reads only the start of its span. A reversed span is filed
as Rust files it, with length 0: in the length-0 group when nonflexible,
in the flexible group otherwise. Track range queries require
initialized endpoints. A missing positioned edge or simple allocation
failure returns GD_SZ_MISSING outside i32.

### Index panics (after the fourth audit)

* The owner has a new method, `fault(edit dst: Slice[u64]) -> bool`. After
  any call that answers false or GD_SZ_NIL where Rust indexes past a row
  (`need`, `intrinsic`, `contribute`, `area`, or `step` result 5), it
  gives that row's length and the index. The adapter performs that index,
  so the panic carries Rust's own message. A poisoned session answers
  false. No shared declaration changes.

### Fourth audit: owner protocol and checks to change

* The owner's `step` is now
  `step(item_count: u64, data, covered: u32, value: i64, cyclic, refused, edit result)`
  with six result words. `covered` and `value` are the placement owner's
  coverage reply for the requested line: 1 for an absent line, 2 with the
  stored delta. K decides that an absent line adds zero (F6). Result word
  0 is 4 where a checked step stopped on an overflow, with the Rust
  operation in word 5, and 5 where Rust indexes past its tracks.
* Overflow follows overflow checks, not debug assertions (F2). The
  adapter opens every session checked (`check_products(0, true)`). On a
  stop it performs the overflowing operation with Rust's own operator: a
  build with overflow checks panics there with Rust's message and Rust's
  partial state; a wrapping build returns, and the adapter calls the new
  `wrapping()` method and repeats the step. Please drop the assertion
  `'check_products(0, cfg!(debug_assertions))' in ...` from
  `oracle/check.py` line 187; the adapter no longer contains that text.
  `coverage.covered_line(axis, line)` is still there.
* Drop `('sizing',sizing)` from `seams.install`; the adapter has no
  BTreeMap import or `unwrap_or_default` for it to patch.
* My integration now uses `place/oracle/integration.py` `overlay` as
  published, which applies the coverage migration once (F1). It no longer
  calls `seams.covered_cells()` or `seams.placement()`.
* The place group's `Placement::covered_line` returns `Option<i64>` and
  drops the cells owner's reply code. The sizing adapter turns `None` back
  into code 1. Publishing the raw reply (`(u32, i64)`) from that accessor
  would let sizing forward it unchanged.
* The layout crates allow no process state
  (`no_process_state_and_interleaved_sessions`), so the adapter keeps
  nothing between calls.

The track group's weight, stage and commit functions are now joined.
Sizing keeps its indexed plan for axes beyond the track draft limit of 4096.
The placement provider supplies resolved indices and geometry supplies
the ContentAlign tag. SILENT-FINDINGS lists geometry outside this group.

### Placement.coverage seam

The sizing adapter now carries the edits of `sizing()` in
`oracle/seams.py`. It has no BTreeMap import, `step` takes
`coverage: &crate::placement::Placement`, and it reads
`coverage.covered_line(axis, line).unwrap_or_default()`.

* Drop `('sizing',sizing)` from `seams.install`. Its first `once` asserts
  `use alloc::collections::BTreeMap;` in the adapter, which is no longer
  there, so the combined assembly fails at that step until it is removed.
  Your integration asserts (`coverage.covered_line(axis, line)`, no
  BTreeMap, `check_products(0, cfg!(debug_assertions))`) still hold.
* My check now reuses three published pieces without editing them:
  `place/check.sh build` with `GRID_STAGE`, `seams.covered_cells()` with
  `seams.placement()`, and `place/oracle/integration.py` `overlay`. A
  change to any of them changes my integrated run.
* The published form lacks one thing for sizing to own the whole read.
  GdSizing and GdPlacementCells are separate owners, so K sizing cannot
  borrow the placement arenas. The adapter forwards the placement
  owner's answer, and the absent-line default (`unwrap_or_default`, an
  absent line contributes zero) is the only coverage decision left in
  Rust. To move it into K, publish either a loan of the placement
  cursor table that another owner can take, or the reply in its raw
  form: `pub fn coverage(axis: u32, line: i64, edit dst: Slice[i64]) -> u32`
  on the cells session, made reachable from sizing (today `occupied` is
  private to placement). Sizing would then pass the code and value to
  `step` and decode 1 as zero, 2 as the value and anything else as a
  protocol failure.

## Audit follow-up

The owner request_line method now writes one line into Slice[i64] and
returns presence separately. This preserves i64::MIN. Query indices and
item counts pass through u64, with bounds checked in K before conversion.
The public grid exchange records are unchanged. Intrinsic returns 0 or 1,
or GD_SZ_NIL on invalid access. The read method accepts three words for
simple results, or six for the trace driver's additional private fields.
The standalone check joins core_power before percentage and isolates
overlay Cargo artifacts. The owner edge call takes a final checked flag. The adapter passes true
and, on the overflow sentinel, performs Rust's subtraction and asks again
unchecked. The public K kernel uses wrapping subtraction for the
unchecked case.

The third-audit round (merged with origin/port/exact3, compiler
335a4d45) added `oracle/sweep.rs`, `oracle/cases.rs` and `oracle/cases.tsv`.
It also adds 29 rows to `oracle/mutations.tsv` (105 in total) and reasons for every
exhaustive kmutate survivor in `mutation-survivors.tsv`.
Please refresh the sizing rows in the lead's
`oracle/provider-mutation-sample.tsv` and `mutation-survivors.tsv`.
Four axis entries and four flex entries in the provider sample now
point to different source lines, including the positioned edge guard.
Regenerate the grid evidence after integration. The disposable sizing
rewrite in arena_stage.py can be retired since both Wasm builds now
run in the group's own check.
The sizing sample in `oracle/kmutate.tsv` includes the column of each
changed token. The seeded regression list in `oracle/mutations.tsv`
also covers the auditor's own probes. No sibling edit is needed for
the shared declarations.
