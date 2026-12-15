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

The checks used Rust fa6a2bcc with rustc 1.100.1 and K 2f0700f0.
Lean certified 523 of 917 sites. Runtime checks remain at 394.

* The optimized, forced-check and Pilot replays passed all 67 tests,
  as did Wasm under Node. The native schema and linked smoke tests
  passed one case each. The harvester reproduced all 670 pinned vectors.
* The generator compared 1,000,000 cases per generated path, including
  176,526 invalid UTF-8 inputs. It also checked the clear predicate for
  all 1,112,064 Unicode scalars. See research.md for the private
  expression checks and the public Rust comparisons.
* The adapter reproduced the same 670 vectors. Bypassing the 28
  exercised ABI entries one at a time changed 23 vector streams and
  aborted five runs. This probe covers only the entries it exercises.
* K refused all 58 named faults. The six kmutate runs sampled 150
  faults. Initially 123 were refused and 27 survived. Regression cases
  now catch 22 of those. The other five are equivalent changes documented
  in mutation-survivors.tsv. No mutation timed out.
* Both exact-core-plan runs passed 457 cases and failed only
  app_and_declared_fixture_plans. Their generated ledgers match byte
  for byte. Both exact-core-cost runs passed 25 and ignored six. Every
  named verdict matched across the two trees.
* Median release time per 830,000 lookups was 18.037 ms in Rust and
  11.355 ms in K. Both processes reported 1,536 KiB peak RSS. The
  shared-host measurements cover field lookup alone.

The repository check passed all 22 tests, issue formatting and
reference validation. I ran the integration and differential phases
separately, distributed the named mutations across four processes,
and verified matching pins, production source and common build results
before combining evidence. The first adapter compile and first malformed
stop regression needed corrections documented in BLOCKERS.md and
research.md.

## Blockers

The stock ledger expects 81 apps and 101 plans. The reference and
adapter both produce 83 apps and 103 plans. The additional plans are
frame and web-fixture/routes/appearance. The aggregate check preserves
the failure and exits nonzero. The original ledger must pass before
rung 3 can be awarded. No local compiler capability blocks these files.

The first dependent tried, exact-core-link, has an example fixture
without Links.clipboard. The check uses exact-core-cost as the real
dependent. The lead join at aa1a78cb3 also references old schema
locations and supplies duplicate providers. A scratch diagnostic
assembled 91 fragments and passed laser check with the shared providers
selected once. NOTES.md records the proposed correction. Shared files
are unchanged. See BLOCKERS.md and evidence.json for failure details.
