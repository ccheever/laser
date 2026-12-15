# Paint group handoff

The five assigned files cover 2,014 physical Rust lines. K implements
all five at rung 2. No assigned file is partial or untouched. No file
has earned rung 3 or 4.

| File | Rust lines | K implementation |
|---|---:|---|
| baked.rs | 382 | Link cursor, typed and dynamic tables, mount and lookup |
| motion.rs | 105 | Press predicates, animation entries and stop lists |
| paint.rs | 1,341 | Constructors, prepared rows, retained values, binding, projection and staged writes |
| paint_field.rs | 142 | Names, side indices and open scalar classification |
| shadows.rs | 44 | Layer lists, equality and reader slots |

The adapter translates records, lends backing memory and typed views,
and invokes plan, style, parser, core, region and window functions owned
by other files. K chooses which completions to request, creates the
tables and stages turn writes. All overlay changes are confined to
scratch. The port still needs the other writers for a wholly K product.

## Results

The checks used Rust fa6a2bcc with rustc 1.100.1 and K 9d7587d8.
Lean certified 601 of 1,111 production sites. Runtime checks remain
at 510. The schema import and linked smoke test each passed one case.

* All 76 replay tests passed on the optimized build, the forced-check
  sanitizer build, Pilot and Wasm under Node. A clean export also
  passed replay without Rust source.
* The generator compared 1,000,000 cases per generated path, including
  176,526 invalid UTF-8 inputs. It also checked the clear predicate for
  all 1,112,064 Unicode scalars. See research.md for private expression
  comparisons and the public Rust APIs.
* The adapter reproduced 670 Rust vectors and 30 private observations.
  The probe recorded 64 distinct call sites. It bypassed each of the
  57 exports and separately skipped each of the 10 callers of shared
  exports. Every skip changed the output or aborted the process.
  It also refused a Rust substitution at just one caller and a call
  whose answer was discarded. The placeholder regression distinguishes
  two dark colours under a common light colour.
* The check rejected all 91 named mutations. The final six kmutate
  reports show 58 refusals and two equivalent changes in 60 samples.
  Both return zero earlier on truncated animation records. The
  motion sampling command reports those edits and exits 1.
  mutation-survivors.tsv explains these and four earlier edits.
* Stock and adapted exact-core-plan each passed 457 tests and failed
  only app_and_declared_fixture_plans. Their census files match byte
  for byte. Stock and adapted exact-core-cost each passed 25 and
  ignored six. Every named verdict matched. The adapted plan and cost
  tests reached 34 and 10 distinct K exports respectively.
* The repository gate passed 22 of 22 tests, issue formatting and
  reference checks. The aggregate integration command still exits 1
  for the two census failures.
* Median release time per 830,000 lookups was 17.644 ms in Rust and
  4.600 ms in K. Both processes reported 1,536 KiB peak RSS. The
  separate scaling run exercises seven workloads through 8,000 entries.
  See AUDIT-RESPONSE.md for measurements and each audit regression.

The differential and integration phases ran separately. The production
source and K archive had matching SHA-256 digests in both builds.
The first Wasm test build exposed a Lean loop limitation recorded in
BLOCKERS.md. The revised test passed on all targets.

## Blockers

The stock ledger expects 81 apps and 101 plans. The reference and
adapter both produce 83 apps and 103 plans. The additional plans are
frame and web-fixture/routes/appearance. The apple-appearance plan
also gains three scroll styles. The aggregate check preserves
the failure and exits nonzero. The original ledger must pass before
rung 3 can be awarded. No local compiler capability blocks these files.

The first dependent tried, exact-core-link, has an example fixture
without Links.clipboard. The check uses exact-core-cost as the real
dependent. The lead's combined source passed laser check with zero
diagnostics and the parent ledger lists the five rows once. The previous
fixes passed independent macOS arm64 verification through rung 2.
On that host both cost suites passed 35 and ignored 17. This round
of regressions and measurements ran on Linux x86-64.
