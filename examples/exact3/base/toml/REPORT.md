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
