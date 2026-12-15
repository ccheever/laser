# TOML reader handoff

The default-feature target is toml 1.2.3+spec-1.1.0 from the Exact3 lock.
The [interface](README.md), [schema guide](ADOPT.md), [coverage ledger](coverage.csv)
and [audit response](AUDIT-RESPONSE.md) apply to the local 16-word event format.

| Highest rung | Complete APIs | Partial APIs | Replayed test rows |
|---|---:|---:|---:|
| 3 | 1 | 3 | 1 |
| 2 | 35 | 3 | 0 |
| 1 or below | 0 | 0 | 0 |

## Ownership

K constructs the ordered table and checks grammar, numeric conversion,
key conflicts and error precedence. It also computes diagnostic text and
ranges. Caller-owned buffers hold the events, index, strings and output.
The adapter converts K events to Rust objects. It keeps Rust's serde
visitors, numeric-string reparse, BTreeMap ownership and Error wrapper.
The reader comparisons check K results before reboxing.

Six API rows remain partial.

| API | Rust work remaining |
|---|---|
| `from_str`, `Value::try_into` | Additional serde targets beyond the thirteen listed schemas, including engine/slice Slice |
| `de::Error::span`, `de::Error::fmt` | Errors from the remaining serde targets and outer formatting in the Rust overlay |
| `to_string` | Custom Serialize field mappings beyond K trees and the supported records |
| `toml!` | Rust token processing and evaluating arbitrary interpolation expressions |

The packaged crate supplies eight position tests and nine doc examples.
The harness also runs the dependent piece-table tests and the committed
783 documents from toml-test-data 2.14.1. The registry archive omits the
upstream standalone test directory. See [BLOCKERS.md](BLOCKERS.md) for
compiler workarounds. No compiler issue blocks these builds.

## Adoption

The fields, number and text copies are byte-identical to base snapshot
006. Its published TOML files still implement an earlier interface.
Stage this directory's modules together. A consumer moving from the
published reader must change the tape stride and sizing together.
The diagnostic change has no corresponding code in the published files.

[Research](research.md) records the earlier width and allocation baselines.
The 99-byte probe used a 1,152-byte caller loan and made zero K heap
requests. These are historical measurements. No new speed claim follows
from the compiler refresh.

## Compiler update 4 verification

The clean macOS arm64 clone at `b75d5acdd` used compiler `9d7587d8`.
[Evidence](evidence.json) records both pins, the binary digest, input
hashes, commands and actual results. This run used the checked-in
adapter lock, including anstyle-wincon 3.0.11, with Cargo offline and
locked. Linux verification remains with the independent auditor.

| Check | Result |
|---|---|
| Lean on native64 and wasm32, per target | Main 1,348 approved and 995 residual. Encoder 1,283 approved and 888 residual. Assemblies overlap. 17 main and 3 additional no-allocation certifications |
| Four replay arms | 493 main and 11 encoder tests each on optimized native, ASan/UBSan, Pilot and wasm32. Separate import tests passed 2 and 11 |
| Document replay | 1,376 documents and 20 positions. Includes all 783 fixture inputs |
| Native comparison in both reader modes | Zero mismatches in 2,500,992 generated and fixture documents plus 1,260 files from the pinned tree |
| Schema comparison | Zero mismatches in 13 million generated cases plus 794 real files |
| Other native comparisons | Zero mismatches in one million rendering cases, one million map sequences and one million record and manifest pairs |
| Integration | 8 packaged units, 9 doctests, 1 dependent unit, 5 dependent integration tests and 4 adapter regressions passed. The latter include 952 reference errors through each of two entry points |
| Forced bypasses | All 16 direct entry skips and all 5 overlay bypass runs failed at runtime as required |

The first clean combined run covered 115 named faults. The second
included eleven additional map faults found by sampling. The two runs
use identical production K. Counts for separate samples and timeouts
are in [the audit response](AUDIT-RESPONSE.md).

All 126 named changes produced runtime test failures in the final
combined run. This includes 63 reader and diagnostic, 19 projection,
6 rendering, 26 map and 12 encoder changes. Both clean clones stayed
unchanged. The tracked evidence is a copy of the second run's output.
