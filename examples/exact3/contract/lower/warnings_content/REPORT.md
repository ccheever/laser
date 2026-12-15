# Content warnings handoff

The warnings_content group covers ten source paths in contract/lower
at Exact3 fa6a2bcc, Rust 1.100.1 and Laser 335a4d45. This report covers
only the assigned group. Production Rust remains in place.

| Highest rung | Files | Assigned source lines |
|---|---:|---:|
| 3 complete | 9 | 1,802 |
| 2 partial | 1 | 481 |
| 0, 1 and 4 | 0 | 0 |
| Total | 10 | 2,283 |

**No rows were raised.** The only unfinished path, counts.rs, now
uses a K arena to track lexical frame lifetimes. K schedules type queries,
tests raw binary64 literals, selects branches and compares complete span
keys. The adapter no longer formats coordinates or labels literals.
The contract-types driver still lacks ct_infer and ct_types_component_scope.
Rust must still materialize Scope and typed arguments and answer requests
for expressions such as identifiers and calls. This dependency holds
back all 481 assigned lines. See [the minimal case](repro/count-scope.lsrk)
and the lane's BLOCKERS.md. Replace the bridge and rerun both suites
before raising the row. No shared type change is requested.

## Reproduction

Run the group's `./check.sh` with the pinned environment and RUST_TREE.
See evidence.json, coverage.csv, NOTES.md and research.md in
examples/exact3/contract/lower/warnings_content. The Rust checkout
is read-only throughout. Cargo runs offline and locked.

| Check | Observed result |
|---|---|
| Rust capture | 217 lower tests including 12 additional fixtures, 177 origin tests, 7,078 calls |
| Three arms | 358/358 groups on 3,876 distinct visitor calls and 172 path vectors |
| Wasm and ABI | 356/356 exported tests and 3,876/3,876 native visitor replies, with short-buffer retries |
| Lean | 2,280 approved and 1,376 residual of 3,656 |
| Mutations | 29 deliberate K faults, 26 skipped calls and a substituted Rust answer rejected. 14/14 kmutate samples rejected, including fresh runs for both changed files |
| Counts | 1,000,000 generated jobs matched unmodified counts.rs, including 679,719 ordered diagnostics. 243 distinct count calls and 18 exact scope traces replayed |
| Bounds | Both count entry points rejected 22 malformed projections. 16,384 frames closed in order with exact and short storage tested |
| Color | 1,000,000 inputs matched, 128 invalid UTF-8 inputs refused, 256 channels exact against libm. Platform powf differed on 23 by at most one ULP |
| Style stress | 5,000 inserts, 10,000 lookups and 5,000 range scans matched Rust on 955 keys |
| K adapter | 205 lower and 177 origin tests passed. Three and two ignored as in stock Rust. 7,565 runtime K calls including 186 count plans |
| Parent join | 325 inputs, two modules checked, zero diagnostics |

The Cargo suites do not exercise every helper directly. Constructed
fixtures and native replay cover the additional operations. The adapter
retains typed attributes and spans for its Rust callers. The map's
ordering, stable slot and optional payload publication run in K.
All mutation results refer to the stated samples, with no exhaustive
claim. The brief excluded reviewers. Astra 6.3, Fable and Neon seats
remain open.

## Failures and limitations

- The pre-change check reproduced the committed evidence. A trailing
  shell assignment failed with `zsh: read-only variable: status`. The
  final run captures the exit code in a writable variable.
- LSR0105 and LSR1003 in the new tests were fixed with take_mut.
  The first scope run passed 34/38. Explicitly close the last active
  frame even when no further row follows. The expanded suite passed
  39/39. An isolated mutation command ran the old fault file and
  reported missing failures 23–28. Passing its working directory
  explicitly reproduced all six failures in the new mutants.
- Empty diagnostic replies use a trailing tab for the third TSV field.
  Git flags these as whitespace. Every visitor record parses as three
  fields and matches the fresh harvest. Other staged files pass the
  whitespace check.
- The parent ledger audit stopped at `AssertionError: contract/lower/src/termination.rs`.
  GROUPS.tsv says done while the term ledger says partial. The parent
  projector resolves the ten assigned rows. Its newline-split convention
  counts 2,293 fields. The assignment counts 2,283 lines. See NOTES.md.
- The initial harness reported E0463 for contract_lower and E0433, “too many
  leading `super` keywords within `crate`”. Link the complete Cargo
  dependency set, match the panic profile and drop pub(super) visibility
  when compiling the private contrast functions at the probe root.
  Generated code produced `error: usage of an unsafe extern block` when
  placed inside contract-lower. A separate scratch binding crate fixed it.
- The first dialog fault passed unexpectedly. SVG shape names, template
  suffixes and short style keys also escaped individual samples. Added
  differential cases and reran each fault. The new type projection first
  produced E0428 for duplicate type_fields. One definition fixed it.
- A run begun before the last 22 fixtures reported `visitor oracle drift`.
  The previous set was a strict subset. A full fresh harvest matched the
  committed set. A pruned mutation copy and the extra color build initially
  omitted the shared type import or file, including `types.lsrk: No such
  file or directory`. Staging the declaration fixed both. The full driver
  then exited successfully.
- `npm run check` attempts reported `ETIMEDOUT` and
  `Gate exceeded its 60-second budget`. Running the parts separately
  passed all seven budget categories, 22/22 cap tests, issue format and
  the LLP reference check with zero errors or unchecked references.
  The combined retry timed out on cap tests, issues and references.

The admission checks enforce byte bounds, text validity and row linkage.
They rely on the producer for well-typed variant arity. The color predicate
returns false if its temporary lowercased byte arena refuses growth.
Allocation exhaustion was not forced during the comparisons.

## Performance

See research.md for paired results, memory and limits. The count
comparison includes the complete adapter on prepared jobs. The sound
comparison uses prepared path patterns. Neither measures an entire
lowering pass. Keep Rust in production.

Across [11 pairs](oracle/count-current.txt) of 16,384 jobs the count
path with K took a median 274.21% longer than optimized Rust, ranging
from 181.42% to 685.32% longer. Rust repeat/Rust ranged from −47.81%
to +81.26%. Independent runs peaked at 62,308,352 bytes for Rust and
62,177,280 for K, including inputs. The machine was shared with other
builds. These measurements show a regression and give no basis for
adoption.

For the prepared sound matcher, eleven pairs of 344,000 comparisons
each returned 106,000 hits per arm. K took a median 42.17% less time
(range 20.24% to 58.87% less). The repeat invocation peaked at
2,686,976 bytes in the shared process.
