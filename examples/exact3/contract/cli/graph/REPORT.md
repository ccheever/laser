# Contract CLI graph handoff

The port is partial. Keep shipping Rust. All five source files have
a K implementation of part of their behavior, and all seven files
have an open provider or integration dependency.

| Highest rung | Files | Assigned lines | Physical lines |
|---|---:|---:|---:|
| 0, partial test capture | 2 | 669 | 667 |
| 1 only | 0 | 0 | 0 |
| 2, partial source | 5 | 2964 | 2959 |
| 3 or 4 | 0 | 0 | 0 |
| Total | 7 | 3633 | 3626 |

[Coverage](coverage.csv) uses the lead inventory, which includes one
final empty segment per file. No whole file is complete or replayed.
See [interfaces](README.md), [join instructions](NOTES.md),
[commands and counts](evidence.json) and [measurements](research.md).

## Second pass

No row rose. K now merges fonts and sounds in sources.rs, validates
local imports and writes their messages or module flags in data.rs,
and selects and stably orders table names in tail.rs. K owns cache
keys and slot assignment in static_data.rs and writes public declaration
paths through bounded windows in load.rs. These replace individual operations in the scratch
adapter. Shipping Rust stays in place. The two Rust test files now
supply 50 snapshots for a graph comparison in addition to hashing.
The snapshots stop before diagnostics and event effects.

## Checks on 3214567e

* Before editing, the full comparison finished with no added failures.
  It had 119 K tests, 129 approved sites, 65 residuals, six samples of
  40 mutations and nine adapter calls.
* The eleven K modules built against base 007 and passed Lean with
  217 of 352 sites approved. The remaining 135 retain runtime checks.
  All 176 tests passed on optimized native, ASan plus UBSan, Pilot and
  Wasm. Every selected native test root completed.
* Generated comparisons matched for one million inputs each to spec,
  extension, digest, TypeScript candidate, inline declaration, byte
  limit, media, local binding, table order, cache and path replacement.
  References include pinned Rust operations and focused equivalents
  for sorting and map lookup. These are section comparisons. No float
  parameters occur.
* The corpus covers 54 code and design observations, 27 static cases,
  160 candidate searches, 14 graph cases and 50 revision hashes. The
  new graph replay covers 33 snapshots from ten dataset tests and 17
  from six locals tests. None exercise a complete K driver.
* The six unchanged samples and five new sweeps contain 440 faults.
  The final run reused ten samples and repeated the binding sweep
  because its scratch command hash changed. The checks refused 432.
  Eight survived at seven distinct changes
  explained in the [ledger](mutation-survivors.tsv). No timeouts in
  the final samples. The first table sweep stalled on a nonadvancing
  mutation. Bounding the loop removed that failure.
* Thirteen generated binding probes each rejected bypass and returning
  the stock result after a changed K answer. Fingerprints cover all
  five installed source files except the linked archive ID. The probes
  exercise the bindings independently. They cannot establish every
  path in every caller. A separate smoke run before the diagnostic change
  passed all 110 adapted library tests.
* Only string table selection and ordering improved at the median
  in both samples. Cache lookup changed sign. The other three
  workloads regressed. See [timing and storage](research.md) for 21 pairs per
  workload. Integrated cost and peak RSS are unresolved.

## Open work

The [reproductions](repro/README.md) give one provider case for each
file. Counts below use physical lines. The lane BLOCKERS.md lists the
compiler diagnostics separately.

1. sources.rs (1478) needs imports' scoped member and use resolution.
   Target admission, session reads, normalization and typing remain
   open. The imports and targets groups still publish only assignments.
2. data.rs (673) needs a TypeScript visitor equivalent to OXC. Package
   resolution, local linking and view admission also remain open.
3. dataset.rs (460) needs driver and runner dataset publication after
   a press. Manifest processing, lowering and hatches stay in Rust.
4. tail.rs (289) needs Forma and lower's folded icon origins, plus
   package design, library, parameter and motion providers.
5. static_data.rs (280) needs a writable declaration lease. The policy
   read, interner, shared payload and attachment are still Rust.
6. load.rs (239) needs the package declaration reader and its located
   refusals. The walk consumes resolved documents.
7. locals.rs (207) needs the checker's scoped local diagnostics and
   downstream VM, layout and runner observations.

The host still supplies file metadata and reads. A single input or
packed key buffer over u32 length remains unresolved. Path rewriting
and missing-import messages support wider output windows. Join the
providers named in [NOTES](NOTES.md) before repeating the live comparisons. No adoption
or rung 3 claim. The lane brief excludes external review, so Astra
6.3, Fable and Neon seats remain open.

## Repository checks

The combined `npm run check` timed out twice in the first pass and
three times here. Two of the latter runs ran out of time in the caps
tests, the other during reference checking. Typical output follows.

```
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
```

All four commands passed separately on the revised checkout. Seven
budget categories passed, 22 of 22 budget tests passed, issue format
passed and ref-check checked 337 documents and 2371 references in
66420 files with zero errors and zero unchecked references. The timed
gate remains a failure. The full comparison uses its own command.

## Thirteen-call integration

The thirteen-call comparison gate finished with `failures []` and no added failures.
Both Cargo arms returned 101. Contract had 2275 passes, 116 named
failures, two ignored tests and one separately reproduced abort in
each arm. All 16 assigned tests passed in both. The dependent
exact-agent-mcp passed all 19 tests in each arm. The failure lists
are identical in evidence.json. The failed targets were compile_cost,
it, llp1248_wave1, pages, ported and vnext.

Selected output from the stock and adapter commands follows.

```
stock    apps/notes/app.contract: 34651132 instructions exceed 33762858; reduce compile work
adapter  apps/notes/app.contract: 35005947 instructions exceed 33762858; reduce compile work
both     fatal runtime error: stack overflow, aborting
both     error: 6 targets failed:
```

Each arm runs stack_depth::deep_whens_fit_a_small_stack alone first.
A SIGABRT there would otherwise stop the rest of the integration binary.
The remaining command excludes only that already-run case. Full logs
are in the cli-graph scratch target under reference.log, adapter.log,
reference_depth.log and adapter_depth.log.
