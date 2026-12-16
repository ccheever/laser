# Web regions handoff

**Keep shipping Rust.** The independent audit refuted the loader's
overlapping-slot behavior. [The response](AUDIT-RESPONSE.md) records the
three original failures, the repair, guard tests and exit-status fixes.
The loader now has a complete experimental implementation within its
u32 slice ABI. Seven source rows still need Rust services and neither
the crate nor either dependent passed in full. The coordinator has yet
to re-audit these changes. The lane permits no additional reviewers,
agents or remote commands, so the Astra 6.3, Fable and Neon seats stayed
open.

| Highest rung | Paths | Rust lines | Scope |
|---|---:|---:|---|
| 3 or 4 | 0 | 0 | No integrated acceptance |
| 2 | 8 | 3,288 | One complete loader of 126 lines and seven partial rows of 3,162 lines |
| 1 | 3 | 440 | Unchanged continuation, scalar and shared-document tests |
| 0 | 2 | 413 | Published typed and cold inputs, browser comparisons blocked |
| Total | 13 | 4,141 | Each assigned path occurs once across the coverage tables |

[Coverage](coverage.csv) names the exact remaining Rust work. The group
has 1,866 lines in twelve implementation files. The [scaffolding
counts](README.md) exclude generated bindings, vendored code and vectors.

## Audit checks

Compiler 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039 ran on macOS arm64
with rustc 1.100.1 and Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
All nine base files match snapshot 007. The [combined build](combined.json)
at 549c1a092f exposed 68 region functions. Native64 and wasm32 each
recorded 4,016 approved and 1,857 residual checks. All 189 calls passed
on the 490,807-byte module. Seven [boundary examples](BLOCKERS.md)
passed optimized native, ASan/UBSan and Pilot.

The initial [full run](evidence.json) rejected all 97 seeded faults.
Its 747 K cases passed on the three laser test arms and wasm32. The
[original mutation sample](oracle/mutation) returned 1 with 92 refusals
and 40 survivors across 132 changes. Five changes were equivalent.
The other 35 now have failing witnesses, including each possible
column of repeated operators. No timeouts counted as detections.

The first full command returned 1 because it counted a browser server
subprocess as an extra Cargo target. Its unchanged Rust hook test
failed against a damaged K library and passed on restoration. All 63
skipped bindings were detected. The corrected parser passed six gate
tests and found matching counts in the raw logs. A fresh full run with
the updated sanitizer is underway.

## Remaining providers

* Literal regions need settled route arms, the active access stream,
  rendered markup and snapshot facts.
* Cold entries need projected controls and activation, stack values,
  prelude and resource lookup.
* Drafts now build a K name index. The host still matches compiled URL
  patterns and owns hint values, rewrites, templates and publication.
* The main splitter needs timer reads, plan traversal, VM evaluation,
  local delivery, scope checks and publication.
* Eligibility needs transitive operations and URL, stack and control facts.
* Name guards need decoded bytecode, active walks, plan cache and VM
  completions.
* Scalar scripts need access sets, expression lowering and helper code.

[Lead requests](NOTES.md) and [reproductions](BLOCKERS.md) identify
the owning services. Browser launches need playwright-core, which the
checkout lacks and the lane cannot install. No multi-GiB allocation was
attempted. Growth and saturation were tested arithmetically.

## Timing and adoption

[Eleven paired samples](baseline.csv) each used 10,000 calls to the
five-slot loader. Median batches took 9.961 ms for optimized shipping
Rust, 16.937 ms for K and 10.180 ms for the Rust control. Median paired
K/Rust was 1.654. The second and tenth ordered ratios were 1.510 and
1.946. Rust won every pair. For 293 output bytes, retained capacity was
377 bytes in K and 512 in Rust. These are buffer capacities, excluding
peak and integrated memory. [Research](research.md) records variability,
comparison limits and profiling work. No adoption or parity claim follows.
