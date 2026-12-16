# Content warnings handoff

The warnings_content group covers ten source paths in contract/lower
at Exact3 fa6a2bcc, Rust 1.100.1 and Laser 3214567e. This report covers
only the assigned group. Production Rust remains in place.

| Highest rung | Files | Assigned source lines |
|---|---:|---:|
| 3 complete | 9 | 1,802 |
| 2 partial | 1 | 481 |
| 0, 1 and 4 | 0 | 0 |
| Total | 10 | 2,283 |

**No rows were raised.** The only assigned partial path is counts.rs.
K now reads syntax spans and literal bits, interns types, owns lexical
and local frames, and replays checked facts by visit and scope. The
lead's six published interfaces are in use. The full-file consumer
reads expression uses and statement lists from a K document. The live
Rust Checked argument supplies a sparse document of spans and numbers.

The remaining 481 lines depend on the contract-types driver. As of
03cc742837 the K tree lacks ct_types_component_scope and ct_infer.
The Rust provider constructs a native argument from the K frame
snapshot and infers arbitrary expressions. It can refuse a resolved
identifier using private Shapes data. See [the precise remaining
interfaces](NOTES.md#for-the-lead) and [the identifier
case](repro/count-scope.lsrk). Keep Rust in production.

## Verification scope

The K-only check passed with RUST_TREE unset. The standalone driver stages the published K modules unchanged and
records their hashes. All 17 base sources match snapshot 007. This
run targets macOS arm64. Earlier archive and Linux cross-checks on
335a4d45 remain historical results in [research.md](research.md).

The fresh seed 813 samples rejected mutations in count_syntax.lsrk
and count_walk.lsrk on 3214567e. The other 32 samples retain their
earlier pins, one on 3214567e and 31 on 335a4d45, including the
[equivalent style mutation](mutation-survivors.tsv). This is a sample.

## Reproduction

Run the group's `./check.sh` with the pinned environment and RUST_TREE.
See evidence.json, coverage.csv, NOTES.md and research.md in
examples/exact3/contract/lower/warnings_content. The Rust checkout
is read-only throughout. Cargo runs offline and locked.

| Check | Observed result |
|---|---|
| Rust capture | 217 lower tests including 12 additional fixtures, 177 origin tests, 7,089 calls |
| Three arms | 381/381 groups on 3,884 distinct visitor calls and 172 path vectors |
| Wasm and ABI | 379/379 exported tests and 3,884/3,884 native visitor replies, with short-buffer retries |
| Lean | 2,762 approved and 1,864 residual of 4,626 |
| Mutations | 33 deliberate K faults, 26 skipped entries, three skipped services, a substituted Rust answer and a replaced K reply rejected. 33 kmutate samples rejected, one equivalent |
| Text | 1,000,000 cases each matched for path masks, template names and ARIA token selection |
| Counts | 1,000,000 generated jobs matched unmodified counts.rs, including 679,719 ordered diagnostics. 243 distinct count calls and 18 exact scope traces replayed |
| Bounds | Both count entry points rejected 22 malformed projections. 16,384 plan frames, 32,769 checked arrow frames and 65,536 bindings passed with exact and short storage tested |
| Color | 1,000,000 inputs matched, 128 invalid UTF-8 inputs refused, 256 channels exact against libm. Platform powf differed on 23 by at most one ULP |
| Style stress | 5,000 inserts, 10,000 lookups and 5,000 range scans matched Rust on 955 keys |
| K adapter | 205 lower and 177 origin tests passed. Three and two ignored as in stock Rust. 8,309 runtime K calls including 186 count plans and 186 checked walks |
| Parent join | All 555 inputs joined, two modules checked, zero diagnostics |

The 186 count walks did not request additional inference in the
stock suites. The generated million-job comparison exercises those
requests, including the negative and shadowed cases.
The stock suites leave six of the 30 entries uncalled. A separate adapter test
covers those six and repeats the light-dark equality check. The adapter
retains typed attributes and spans for its Rust callers. The map's
ordering, stable slot and optional payload publication run in K.
All mutation results refer to the stated samples, with no exhaustive
claim. The brief excluded reviewers. Astra 6.3, Fable and Neon seats
remain open.

## Failures and limitations

- The standalone build initially reported LSR0203 for the missing
  ClLocalScope import and LSR0202 for unused cs_file_publish. The
  consumer now names the cursor type and publishes a supplied File.
- Lean reported `cl_warnings_count_walk failed Lean cutpoint check`.
  Extracting the parameter loop alone failed again. Checking one
  event in a helper let the full loop pass without disabling checks.
- The current provider bridge rebuilds the prefix at each inference
  miss. Repeated checked-table construction and linear lookup are
  expensive for many holes. See the performance notes in research.md.
- The parent inventory passed. It counts each trailing split field,
  giving 2,293 fields for the 2,283 assigned lines.
- The previous controls color alias failure is resolved in the
  integrated tree. All 555 inputs now check together.
- The first native build reported `place native imports before all
  declarations`. Moving the shared import ahead of the joined sources
  fixed the static build.
- The repository wrapper reached its 60-second budget during reference
  validation. All seven budget categories, 22 cap tests and issue
  checks passed. Running `python3 -B ref-check` separately checked
  337 LLP documents and 2,305 references with zero errors and zero
  unchecked references.

## Earlier audit failures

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
  counts 2,293 fields. The assignment counts 2,283 lines. This audit now passes.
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

The [count comparison](oracle/count-scopes.txt) ran 16,384 jobs
per arm in each of 11 pairs. Every arm returned 11,160 warnings.
Including projection and type conversion, the K path took 6.08 times
as long as optimized Rust at the median (range 4.65 to 9.12 times).
The Rust repeat varied from −15.78% to +205.23%.
[Peak process RSS](oracle/count-scopes-rss.txt) was 61,915,136 bytes
for Rust and 62,898,176 bytes for K, including prepared inputs.

The [prepared sound matcher](oracle/paths-scopes.txt) took a median
38.24% less time (range 33.26% to 45.04% less) at 106,000 hits per
344,000 comparisons. A [repeat](oracle/paths-scopes-repeat.txt)
took a median 33.02% less and [peaked](oracle/paths-scopes-rss.txt)
at 2,670,592 bytes combined. The count regression remains open.
Neither comparison establishes integrated parity.
