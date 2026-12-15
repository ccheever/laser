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

## Seven audit steps

1. Laser reported 335a4d45, matching Update 6 and K_PIN. The Rust
   compiler reported 1.100.1. The unchecked route invariants listed
   for contract/lower are absent here. All local single-precision
   arithmetic uses typed constants.
2. Extracted `git archive HEAD` at 886b5ee7f. The macOS arm64 runner
   writes evidence and record-mode vectors under CARGO_TARGET_DIR.
   All 166 group, base and shared files had the same SHA-256 before
   and after the full check and benchmarks. Cargo checked the installed
   adapter and both suites for x86_64-unknown-linux-gnu. Linux execution remains unverified.
3. With RUST_TREE unset in the archive, `./check.sh k` passed the
   three-arm, Wasm, native, deliberate fault and bypass comparisons.
4. A separate positive adapter test exercises the public operations
   missing from the original suites. Seven calls in one additional test
   brought the combined trace to all 27 entries.
5. The runner verifies unique ownership and physical newline counts for
   the ten source files. No separate test file is assigned to this group.
6. The style insertion path rejects a malformed index before reporting
   capacity exhaustion, even at u32::MAX. The check exercises exact
   capacities, short buffers, bad payloads and deep count frames.
7. For seed 813, the tests rejected 31 of 32 mutations. The one equivalent change
   is explained in mutation-survivors.tsv. All samples used 335a4d45.
   Eleven are retained from unchanged files.

## Reproduction

Run the group's `./check.sh` with the pinned environment and RUST_TREE.
See evidence.json, coverage.csv, NOTES.md and research.md in
examples/exact3/contract/lower/warnings_content. The Rust checkout
is read-only throughout. Cargo runs offline and locked.

| Check | Observed result |
|---|---|
| Rust capture | 217 lower tests including 12 additional fixtures, 177 origin tests, 7,089 calls |
| Three arms | 378/378 groups on 3,884 distinct visitor calls and 172 path vectors |
| Wasm and ABI | 376/376 exported tests and 3,884/3,884 native visitor replies, with short-buffer retries |
| Lean | 2,280 approved and 1,376 residual of 3,656 |
| Mutations | 29 deliberate K faults, 26 skipped calls and a substituted Rust answer rejected. 31 kmutate samples rejected, one equivalent |
| Text | 1,000,000 cases each matched for path masks, template names and ARIA token selection |
| Counts | 1,000,000 generated jobs matched unmodified counts.rs, including 679,719 ordered diagnostics. 243 distinct count calls and 18 exact scope traces replayed |
| Bounds | Both count entry points rejected 22 malformed projections. 16,384 frames closed in order with exact and short storage tested |
| Color | 1,000,000 inputs matched, 128 invalid UTF-8 inputs refused, 256 channels exact against libm. Platform powf differed on 23 by at most one ULP |
| Style stress | 5,000 inserts, 10,000 lookups and 5,000 range scans matched Rust on 955 keys |
| K adapter | 205 lower and 177 origin tests passed. Three and two ignored as in stock Rust. 7,565 runtime K calls including 186 count plans |
| Parent join | 325 inputs, two modules checked, zero diagnostics |

The stock suites leave six entries uncalled. A separate adapter test
covers those six and repeats the light-dark equality check. The adapter
retains typed attributes and spans for its Rust callers. The map's
ordering, stable slot and optional payload publication run in K.
All mutation results refer to the stated samples, with no exhaustive
claim. The brief excluded reviewers. Astra 6.3, Fable and Neon seats
remain open.

## Failures and limitations

- The first archived capture failed with `ld: library 'content' not found`.
  A cached Cargo build script from an earlier experiment requested the
  K library in the Rust-only phase. Moving the affected build artifacts
  aside removed the stale directive. Use a fresh target directory for
  an independent audit.
- The first style sample missed two capacity mutations and an equivalent
  boundary. The contrast sample missed treating a named expression as
  a literal color. Tests now include full indexes and the same spelling
  as a string and an identifier. The focused recorder also observed an
  operation 12 split alongside the expected operation 14 cases.
- The first admission test used the reserved word out and reported
  `LSR0002`. Renaming the buffer to dest fixed the test.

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
  fields and matches the fresh harvest. The current audit diff passes
  the whitespace check.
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

The [count comparison](oracle/count-audit.txt) ran 16,384 jobs per
arm in each of 11 pairs. With projection and type conversion, K took
a median 177.69% longer than optimized Rust (range +107.44% to
+678.05%). Every arm returned 11,160 warnings. The Rust repeat ranged
from −18.57% to +368.86%. Separate runs peaked at 62,029,824 bytes
for Rust and 62,341,120 bytes for K, including the prepared inputs.

The [prepared sound matcher](oracle/paths-audit.txt) took a median
39.63% less time (range 36.34% to 39.94% less) with 106,000 hits per
344,000 comparisons. The repeat peaked at 2,703,360 bytes combined.
These shared-machine measurements leave the count regression open.
