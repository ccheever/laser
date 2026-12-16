# Projection handoff

The audit findings are addressed in AUDIT-RESPONSE.md. No file changed
status or rung. The remaining ownership gaps are listed in BLOCKERS.md.

* **publication.rs** now uses CeProjectionLoan to keep the current
  projection and a candidate separate until the scene encoder decides.
  K retains both child span pages. The route index and inspector control
  words replace the persistent entry and pushed mirrors. K determines
  staged installation order. The handles still need an owner for typed
  tables, sides, child IDs, numbers and native payloads.
* **publication/structure.rs** now uses CeBuilt to index fresh and
  held keys, suppress overridden keys and bind visits by preorder.
  K heap-sorts held updates before merging the fresh ranges.
  Rust still transfers staged numbers, published rows and side payloads.
  CeBuilt needs a staged numbering handle and a consuming install.
* **image_sizes.rs** now checks the live projection before and after
  the reader loan and validates the corresponding child ranges. The
  remaining boundary is a live CoreSession reader and atomic layout
  transaction including set_intrinsic_sizes.

| Highest rung | Files | Assigned lines | Scope |
| --- | ---: | ---: | --- |
| 0 or 1 | 0 | 0 | None |
| 2 | 3 | 3,543 | Partial source files |
| 2 | 2 | 1,387 | Rust tests replayed |
| 3 or 4 | 0 | 0 | Whole package blocked |

All five files have differential evidence. The brief counts 4,930
assigned lines. The lead inventory accepts the same five paths with
one additional line each. Neither total measures lines replaced.
No source file is complete.

The epoch owner retains a descriptor per offer. Structural installation
rescans the child widths after acceptance. If allocating that page
fails, the scene may already have changed. These costs and the missing
atomic transfer are outside the child-order benchmark.

## Checks

* Compiler 3214567e49, Exact3 fa6a2bcc and rustc 1.100.1 (20ddd0171 2026-11-25).
  Run `./check.sh` in the group directory for the comparison
  recorded in evidence.json. The check returned zero. It compares
  whole-package failures against stock as described below.
* Lean verified the release program for native64 and wasm32. Each
  target had 685 approvals and 585 retained checks. The 253-input
  lead assembly at aa4e82d684 passed laser check. No claim is made
  about the combined runtime of every group's adapter.
* All 313 reference observations matched, and 183 cases in 13 suites
  passed on optimized native, sanitized native, Pilot and Wasm.
  All 39 deliberate changes failed, including m2, m4, m7 and m11.
  The clean K-only run used committed sources without a Rust tree.
* Rust component tests made 1,021,810 comparisons across 66 functions
  and methods. All 32 audit omissions have Rust expectations. All
  58 binding bypasses failed, even when given the expected scalar.
  The nine separate engine bypasses caused real failures in routing,
  image handling, native views, publication and structural tests.
* The seeded drivers ran one million inputs per text entry including
  the new media reader, one million float cases per entry, 16,384
  each for reorders, epochs and visit bindings, and 100,000 ordered
  map operations. Five walk sizes and eight reverse-order sizes
  matched, as did the raw weight overflow probes under both Rust
  arithmetic settings.
* The unmodified assigned tests passed through the projection bridge,
  14 native_views and three wave2_image_sizes. All 81 engine library
  tests and 41 exact-engine-worker tests passed.
* Five updated Wasm sweeps rejected 197 of 200 samples. Across all
  13 implementation files, 514 of 520 were rejected, with no timeouts.
  See mutation-survivors.tsv for the six equivalent changes and
  oracle/mutations/pins.tsv for pins and input hashes.
* The repository gate exited 1 with ETIMEDOUT and the message
  `Gate exceeded its 60-second budget.` All four parts exited zero
  separately. Seven budget categories passed, caps tests passed
  22/22, issue format passed and ref-check reported 337 LLP documents,
  2,371 references in 66,342 files, zero errors and zero unchecked.

## Performance

The 65,536-row reverse case took a median 8.81 ms in K and 0.26 ms
in Rust. At 80,000 rows the medians were 11.54 ms and 0.26 ms. The
child-order benchmark used 256 calls on 2,048 children, with medians of
15.91 ms for K and 7.55 ms for Rust. See oracle/bench.tsv for five
pairs per input and peak process RSS, and research.md for limitations.

## Rung 3 remains blocked

Stock and adapted package tests both exited 101 compiling contract.
The comparison requires the same test name, compilation phase, single
error and location. It fails on a difference. The Rust package suite
itself remains incomplete.

```text
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
```

No pin or fixture changed. The lead still lists the live reader,
layout transaction, scene tables and numbering interfaces as open.
The outstanding providers in ../SEAMS.tsv are ReaderProjection,
Session.set_intrinsic_sizes, Tables, Sides, HostRow, PublishedRows,
NodeNumbers and StagedNumbers.

The adjacent adapter probe also stopped in the lead's publish step
at aa4e82d684 with LSR0101 for CeShown and CeSpan. In scratch the
publisher group's shared definitions restored queue generation.
The next step for the lead is to include those providers and wire
CePublishView and state::Loans. See NOTES.md. The probe checked the
transformed sources only. It did not run the combined engine.
