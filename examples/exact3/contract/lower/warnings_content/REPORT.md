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

## Component lookup at 2eb275736a

**No row was raised.** The sole partial row is counts.rs. The
[published module](../vendor/contract/types/shared/component_lookup.lsrk)
now supplies the component directory, child frames, name resolution
and checked occurrence lookup. K decides bound identifier holes
using the selected declaration and the collection read span. The
adapter no longer calls Types::component_scope.

The checked reader cannot produce a missing type for a computed
operand such as `quantity + 1`. The [remaining interface](NOTES.md#for-the-lead)
needs the expanded use and active frame, action context and shapes.
Rust still provides contract_types::infer for these misses, unbound
names and initializers requiring full types. The disposable test copy
lends private metadata through [two small methods](oracle/adapter/checked_bridge.inc).
It retains the original inference bodies. The reference checkout is
unchanged. [The earlier audit response](AUDIT-RESPONSE.md) covers F1–F7
and G1–G5.

## Verification scope

The K-only check passed with RUST_TREE unset in a clean archive with
an empty compiler cache. The driver stages the published K modules unchanged and
records their hashes. All 17 base sources match snapshot 007. This
run targets macOS arm64. Earlier archive and Linux cross-checks on
335a4d45 remain historical results in [research.md](research.md).

Only count_walk.lsrk changed in production K. Seed 813 rejected
23 of its 24 sampled faults. The remaining [equivalent change](mutation-survivors.tsv)
removes a redundant comparison after publishing one component.
The [ledger](oracle/km-sample.tsv) retains 90 earlier samples on
3214567e. The [manifest](oracle/sample.json) records the current
dependencies and replay inputs. No other implementation file was swept.

## Reproduction

Run the group's `./check.sh` with the pinned environment and RUST_TREE.
See evidence.json, coverage.csv, NOTES.md and research.md in
examples/exact3/contract/lower/warnings_content. The Rust checkout
is read-only throughout. Cargo runs offline and locked.

| Check | Observed result |
|---|---|
| Rust capture | 223 lower tests including 18 additional fixtures, 177 origin tests, 7,420 calls |
| Three arms | 398/398 groups on 4,003 distinct visitor calls and 172 path vectors |
| Wasm and ABI | 395/395 exported tests and 4,003/4,003 native visitor replies, with short-buffer retries |
| Lean | 2,873 approved and 1,988 residual of 4,861 |
| Mutations | 49 deliberate K faults, 28 skipped entries, three skipped services, a substituted Rust answer and a replaced K reply rejected. 31 live reply changes and the new binding replacement rejected. The sample ledger has 111 refusals and three equivalents |
| Text | 1,000,000 cases each matched for path masks, template names and ARIA token selection |
| Counts | 1,000,000 generated jobs matched unmodified counts.rs, including 679,719 ordered diagnostics. 252 distinct count calls and 18 exact scope traces replayed |
| Bounds | Both count entry points rejected 22 malformed projections. 16,384 plan frames, 32,769 checked arrow frames and 65,536 bindings passed with exact and short storage tested |
| Color | 1,000,000 inputs matched, 128 invalid UTF-8 inputs refused, 256 channels exact against libm. Platform powf differed on 23 by at most one ULP |
| Style stress | 5,000 inserts, 10,000 lookups and 5,000 range scans matched Rust on 955 keys |
| K adapter | 205 lower and 177 origin tests passed. Three and two ignored as in stock Rust. 10,512 runtime K calls including 186 count plans and 186 checked walks |
| Parent join | 720 inputs, three modules, zero diagnostics with groups.production_source |

Each of the 186 stock plans finished in one walk without an
additional inference request. The generated million-job comparison exercises those
requests, including the negative and shadowed cases.
The stock suites leave six of the 31 entries uncalled. Nineteen extra
adapter tests make 2,787 calls and reach all six. Rust and K matched
6,714 ordered results by test and operation. These include 204 complete
filtered warning lists. Each of 31 changed K replies was detected in a
separate run of a test that passed with the ordinary return. The adapter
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
- The earlier parent join reported eight unresolved Plan and style
  calls. The new production join stages their dependencies and passed.
- The initial component child call reported LSR0107 for as_slice on a
  u32 arena. The helper now borrows space after the result words.
- Git flags a trailing tab on a visitor vector with an empty reply.
  That separator preserves the required third TSV field.
- A single tree needs u32 offsets. The adapter rejects a projection at
  4 GiB. Arbitrary splits would lose ancestor context, site identity and
  first-match order. An oversized segmented reader remains open.
- Before the fix the independent Rust sound vector failed on all three
  arms, 6/7 tests passed. The old archive also failed sound_separators
  with one displayed hole. The final build passes both tests.
- The first fixture attempt returned E0597 for a temporary Checked file.
  Keeping the job and borrow in the same iteration resolved it. The
  audit shorthand also failed to parse without an explicit return type.
- The first parent assembly reported that num/records.lsrk differed
  from the shared copy. base.txt now selects the parent records once.
  The full group uses the refreshed vendor copy. See NOTES.md.
- The first native build reported `place native imports before all
  declarations`. Moving the shared import ahead of the joined sources
  fixed the static build.
- The first full run reached the final source check and reported
  `AssertionError: input changed during check`. I moved the number
  record selection into the standalone join while the old Python
  module was still loaded. Standalone K bytes were identical. I
  restarted the full command with the final recipe. It passed and
  published fresh evidence. The source digest matches the clean archive.
- The first concurrent timer link reported E0463 for contract_lower.
  A stock release build could replace the library at the path recorded
  by the checked bridge build. The timer now reacquires those artifacts
  before linking and runs after the checked job.
- `npm run check` exhausted its 60-second budget at the reference check.
  The seven budget categories, 22 cap tests and issue checks passed.
  `python3 -B ref-check` separately checked 337 LLP documents and 2,549 references
  with zero errors and zero unchecked references.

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
  fields and matches the fresh harvest. The audit diff has 11 empty replies flagged this way.
  All other changes pass the whitespace check.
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
They rely on the producer for well-typed variant arity. The test bridge rejects projections exceeding u32 extents.
The color predicate returns false if its temporary lowercased byte arena refuses growth.
Allocation exhaustion was not forced during the comparisons.

## Component scope performance

Run `python3 -B oracle/count_bench.py` after the full check. Repeat with
`WC_COUNT_COMPONENT=1` for state reads, addition, local shadowing and
restoration. Each run compares the exact diagnostics for 2,048 prepared
jobs before timing, warms both visitors and repeats each job eight times
per arm. The first arm alternates over 11 pairs. Each pair ends with a
Rust repeat. Times include the K projection and remaining native calls.
Parsing and initial checking are outside the timed loop.

| Jobs | Warnings per arm | Median Rust ms | Median K ms | Paired K/Rust median (range) | Rust repeat/Rust range |
|---|---:|---:|---:|---:|---:|
| [Mixed](oracle/s-count.txt) | 11,160 | 16.03 | 85.51 | 5.43 (2.74–13.97) | 0.67–1.13 |
| [Component](oracle/s-component.txt) | 57,344 | 23.98 | 183.20 | 7.31 (4.19–35.51) | 0.72–1.60 |

Separate processes peaked at [62,210,048 bytes for Rust and 62,996,480 for K](oracle/s-count-rss.txt)
on mixed jobs and [65,634,304 and 66,650,112 bytes](oracle/s-component-rss.txt)
on component jobs, including prepared inputs. These are observed ranges
on a shared host. Every K sample took longer than its paired Rust run.
The measurements cover the count visitor with its adapter. Whole-system
parity remains unresolved. Keep Rust in production.

## Historical measurements before the component change

These are paired elapsed times on a busy macOS arm64 host. Ranges
give the extremes of the paired ratios. The extra Rust run measures
noise. Costs cover the individual visitors, excluding a full lowering
pass. Raw samples and peak process memory are linked below.

| Workload | Median K/Rust | Range | Rust repeat/Rust |
|---|---:|---:|---:|
| [344,000 prepared sound matches](oracle/paths-g.txt) | 0.59 | 0.43–0.75 | 0.71–1.36 |
| [Sound repeat](oracle/paths-g-repeat.txt) | 0.67 | 0.37–1.12 | 0.48–1.38 |
| [16,384 count jobs with the adapter](oracle/count-g.txt) | 5.56 | 3.41–10.98 | 0.48–1.84 |
| [40,000 state siblings with projection](oracle/wide-g.txt) | 2.60 | 2.39–2.92 | 0.87–1.11 |
| [2,000 SVG targets and uses with projection](oracle/wide-g.txt) | 3.39 | 3.06–4.37 | 0.92–1.11 |

Each sound and count comparison used 11 pairs. All arms returned
106,000 sound hits and 11,160 count warnings per pair. The wide
comparison used seven pairs per size. The prepared state traversal
alone took 0.635 ms at 40,000 siblings. The adapter took 1.339 ms
including projection. Rust took 0.544 ms.

Peak RSS in bytes was [2,686,976 combined](oracle/paths-g-rss.txt)
for the sound comparison. For [count jobs](oracle/count-g-rss.txt)
it was 62,291,968 for Rust and 62,537,728 for K. For the
[wide runs](oracle/wide-g-rss.txt) the peaks were 28,131,328 and
31,260,672. Prepared inputs contribute to these peaks. Whole-system
parity remains unresolved. Keep Rust in production.
