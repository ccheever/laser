# oracle_turns: research notes

The lead ports this group (GROUPS.tsv `lead`). These notes cover the
K slices so far. They follow laser/CLAUDE.md "Reassess each Laser K
port", without the panel review the brief excludes.

## What is in K

| K | Rust (pinned fa6a2bcc) | Rust lines | K lines |
| --- | --- | ---: | ---: |
| support.lsrk | script_bytes.rs (bodies, failures), collections.rs | about 55 | 200 |
| sensitive.lsrk | routes.rs `prop`, `ops`, `sensitive` | 45 | 100 |
| kept.lsrk | routes.rs `visit_frame`, `kept_controls` | 80 | 175 |
| fixture_text.lsrk | turn-correctness.rs fixture text (8 functions) | 180 | 330 |

The host still owns:
- Brotli (an external crate; the brotli seam);
- filling the plan tables (shared/adapter/plan_view.rs, plus each
  slot's owner arm and the router slot for kept.lsrk);
- compiling contracts;
- the engine trace runner in routes.rs (`Trace`, `own_editors`,
  `restore_rows`, `admission`), which drives exact-core-engine.

## Correctness evidence

[observed] Each file passes Lean on native64 and wasm32. Its tests pass
on native-o3, ASan/UBSan, Pilot and Wasm. oracle/check.py
records the counts in evidence.json.

[observed] oracle/differential.rs includes script_bytes.rs and
collections.rs unchanged and compares them with K. oracle/plans.rs cuts
routes.rs from `type KeptRow` to the end of `kept_controls` verbatim. On
every compiled route, app and corpus contract, and on generated
attribute variants, it compares:
- each node's `sensitive`;
- the any-node guard;
- every slot's `visit_frame`, including one slot past the end;
- `kept_controls`.

It also asserts routes.rs's `tabs_own_editors_follow_plan_eligibility`
counts (1, 0, 0) on the K. A Rust panic is a verdict (-2), and K must
report it at the same place.

[observed] Seeded faults: every line in oracle/check.py's fault lists
must be refused by the tests or by a differential. kmutate (`--max 40`)
results and survivors, with reasons, are in mutation-results.tsv and
mutation-survivors.tsv.

## Divergences by design

- [observed] A plan whose code spans leave the code pool cannot come
  from the compiler. plan.code would panic on it; K matches no pattern
  there. A literal naming no plan string is the exception: it is
  reported as the Rust panic (-2).
- [observed] `visit_frame` on a cyclic arm chain does not return in
  Rust. K bounds the walk by the arm count and reports -2.
- [observed] Rust's `ops` unwraps decode errors, so malformed code
  panics. K compares exact byte patterns. This is the same decision
  only because every opcode in these patterns has one operand:
  - LoadSlot u32;
  - LoadItem and Field u16;
  - Call u8;
  - Return none.

  For these, equal (opcode, first operand) lists mean equal bytes. A
  pattern with a multi-operand or F64 opcode would need a K decoder.

- [observed] `stack_visit_loop` sums `str::lines` lengths plus one and
  splits there. A CRLF line counts one byte short, so the cut moves one
  byte earlier per CRLF line, and the split panics off a character
  boundary or past the end. fixture_text.lsrk reproduces this exactly:
  - `lines` drops a carriage return only before a line feed;
  - -2 is returned where `split_at` or `line[2..]` panics.

  The text differential covers it with generated CRLF and non-ASCII
  sources.

## Authoring friction

- [observed] A function cannot return a byte-string literal as a slice
  (LSR1002, "returns a second-class view without exactly one `project`
  root parameter"). The tests use a private `const ...: Slice[u8]`
  instead.
- [observed] An `edit` slice parameter has no `as_slice`; `take(n)` gives
  the read-only view. A call that reads a buffer (`d.as_slice()`) and
  writes it (`edit dst: d.as_mut_slice()`) as two arguments is an
  aliasing error (LSR1003), so the tests bind the result first.
- [observed] `out` is a keyword; `.as_mut_slice().take(n)` gives an
  immutable slice, so short output buffers are separate FixedArrays.
- [observed] The opcode, enum and property ids are copied from
  plan/tables/format.json and kernel/tables/schema.json into K
  constants. Seeded faults on each constant are refused, but a K table
  published by the plan and kernel owners would remove the copy
  (NEEDS.md, plan).
- [observed] derives/visit.lsrk (`web_derives_field`) ports the same
  password and autofill-token tests for web/src/visit_writes.rs. The Rust
  also keeps two copies (visit_writes.rs `autofill` and routes.rs
  `sensitive`). sensitive.lsrk keeps its own, because importing derives'
  function would also bring in its UTF-8 check (base). Plan strings are
  already valid UTF-8, so that check is not needed here.

## Cost

[inferred] These are test-support predicates over a few hundred plan
rows, not a shipping path, so no timing baseline was recorded. The K
calls allocate nothing (no_gc on every function); the Rust allocates an
`ops` vector per property read.
