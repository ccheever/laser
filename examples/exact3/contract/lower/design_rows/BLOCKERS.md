# Design rows

## Friction

* Each mutable slice needs its own edit keyword. Writing
  `edit kept, omitted: Slice[u32]` produced
  `[LSR1003] cannot write to read-only slice parameter omitted`.
  I used `edit kept: Slice[u32], edit omitted: Slice[u32]`. A
  group annotation could cover both if the syntax distinguished it.
* For a prefix of writable storage, I wrote
  `edit dst: dst.as_mut_slice().take_mut(0)`. The shorter
  `edit dst: dst.as_mut_slice().take(0)` gives
  `expected MutSlice[u32], found Slice[u32]`. I wanted the slice
  operation to infer the writable loan from the edit argument.
* For growing scratch IDs I used a caller loan
  `edit ids: Slice[u32]`. I wanted to grow an Arena in K and call
  `cl_rows_grouped(keys:,edit dst: ids.as_mut_slice())`.
  The compiler reported `[LSR0107] Error line 4473:3 (1186245..1186306): unknown Arena method \`as_mut_slice\``.
  The caller provides one disjoint ID per occurrence.
* The original class cross product had nested loops in
  `cl_control_roles_rows`. The output included
  `new.cl_control_roles_rows (function 283), declared on K line 3629: Lean cutpoint check failed. Function not proved. See loops on K lines 3633, 3637, 3639, 3643.`
  Splitting the work into cl_dr_extend and cl_dr_given handles this.
  I would prefer an indication of the conflicting loop invariant.
* A K record name left in a comment must not count toward the import
  list. The minimal projection `from "types.lsrk" import ClRow`
  followed by `// ClRow` and an unrelated scalar function produces
  `[LSR0202] unused import \`ClRow\` from module \`types\` (Go/Roc hygiene rule)`.
  The trimmed mutation runner now excludes comments. A generated
  import list based on lexical uses would save this pass.

## Remaining producer dependency

The design group has an interface and no landed K body for the
retained scan, profiles, folding, binding and theme leaf traversal.
A concrete call that still needs that producer is the Rust
theme/rows.rs judged path, which first binds a folded design and
then asks values to judge each reached row in that same LowerCx.
A K call to cl_theme_bind has no definition to link in this join.
That code belongs to the design writer. The contract forbids this
lane from installing a second writer in the shared group.

K already owns the retained row and place buffers, file request
protocol, type program, candidate and ordering decisions. Until
the generation is available the adapter supplies pinned Rust
capture and service objects, drives the type operations and lends
a quiet sink. Captures stored after returning to Rust still keep
Rust-owned scope, shape, font and AST payloads. This leaves rows.rs
partial. There is no unresolved compiler failure.

## Shared check observations

The parent coverage audit reports
`AssertionError: contract/lower/src/termination.rs` at inventory.py:41.
The manifest marks term done while its own coverage file still has
partial entries. The projection of the three assigned rows succeeds.
Only the lead and term writer can reconcile that shared state.

The shared styles installer stopped with `AssertionError` on
`assert 'omitted_styles' not in text` at install_styles.py:57.
The joined harness adjusts the empty map spelling in the private
copy of expressions' eval.rs, leaving the shared checkout unchanged.
This allowed the assembled contract-lower suite to pass.

The optional parent runner stopped after the dependent suite with
`dependent did not reach locale modules ['intersect']`. Both Cargo
suites passed, but the origin tests reached frames, live_time, media
and strings only. The expected intersect trace is outside these three
paths. The check remains enabled and exits nonzero. The lead can
inspect the missing call and the recorded traces in joined.json.
