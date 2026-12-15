# TOML reader handoff

The target is toml 1.2.3+spec-1.1.0 with default features from the Exact3 lock.
The [interface](README.md), [schema guide](ADOPT.md), [coverage ledger](coverage.csv)
and [audit response](AUDIT-RESPONSE.md) apply to the local 16-word event format.

| Highest rung | Complete APIs | Partial APIs | Replayed test rows |
|---|---:|---:|---:|
| 3 | 0 | 4 | 1 |
| 2 | 35 | 3 | 0 |
| 1 or below | 0 | 0 | 0 |

## Ownership

K constructs the ordered table and checks grammar, numeric conversion,
key conflicts and error precedence. It also computes diagnostic text and
ranges. Caller-owned buffers hold the events, index, strings and output.
The adapter passes K numeric payloads to the document deserializer
without parsing their text. Rust visitors still construct owned objects
for the integration API. The independent comparison checks both K orders,
keys, values and ranges directly.

Seven API rows remain partial.

| API | Rust work remaining |
|---|---|
| `Table::from_str` | Rust serde builds the owned BTreeMap and Vec values from K events |
| `from_str`, `Value::try_into` | Rust visitors and additional serde targets beyond the thirteen listed schemas, including engine/slice Slice |
| `de::Error::span`, `de::Error::fmt` | Spans and messages of additional visitors. Rust also assembles key paths and the final line from K context and message |
| `to_string` | Custom Serialize field mappings beyond K trees and the supported records |
| `toml!` | Rust token processing and evaluating arbitrary interpolation expressions |

The packaged crate supplies eight position tests and nine doc examples.
The harness also runs the dependent piece-table tests and the committed
783 documents from toml-test-data 2.14.1. The registry archive omits the
upstream standalone test directory. See [BLOCKERS.md](BLOCKERS.md) for
compiler workarounds. No compiler issue blocks these builds.

## Adoption

[Snapshot 007](../snapshot/007/INDEX.md) publishes the corrected
reader and position module. Its fields, number and text files match
the vendor copies byte for byte. The reader now uses **16 words per
event**. When moving from 006, update allocation and indexing together.
The optional formatter, map, projection and encoder modules are in
this crate. A scratch copy of cli/governs failed the audit's overflow
extension probe before updating its reader and passed with 007. The
downstream checkout was left untouched.

[Research](research.md) records the compiler comparison, timing and
allocator probe. On the 99-byte input K used a reusable 1,152-byte loan
and made zero heap requests.

## Compiler update 6 verification

The clean macOS arm64 clone at `d0eab751f` used compiler `335a4d45`.
[Evidence](evidence.json) records the pins, binary digest, input
hashes, commands and results. Both Cargo builds used offline locked
resolution. The independent Linux audit covered the preceding revision.
This update was checked locally on macOS.

| Check | Result |
|---|---|
| Lean on native64 and wasm32, per target | Main 1,349 approved and 994 residual. Encoder 1,284 approved and 887 residual. Assemblies overlap. 17 main and 3 additional no-allocation certifications |
| Four replay arms | 496 main and 11 encoder tests each on optimized native, ASan/UBSan, Pilot and wasm32. Separate import tests passed 2 and 11 |
| Document replay | 1,385 documents and 20 positions. Includes all 783 fixture inputs |
| Native comparison in both reader modes | Zero mismatches in 2,501,001 generated and fixture documents plus 1,260 files from the pinned tree |
| Schema comparison | Zero mismatches in 13 million generated cases plus 794 real files |
| Other native comparisons | Zero mismatches in one million rendering cases, one million map sequences and one million record and manifest pairs |
| Integration | 8 packaged units, 9 doctests, 1 dependent unit, 5 dependent integration tests and 5 adapter regressions passed. The latter include 957 reference errors through each of two entry points |
| Forced bypasses | All 17 direct entry skips and all 7 overlay bypass runs failed at runtime as required |
| Named mutations | All 129 caused runtime failures. The suite includes 66 reader and diagnostic, 19 projection, 6 rendering, 26 map and 12 encoding changes |

The separate random sweep of reader and diagnostic code recorded
74 nonzero exits, four initial passes and two timeouts in 80 attempts.
Two passes were equivalent and the two others now fail the named suite.
Timeouts are excluded from the refusal count. [Audit response](AUDIT-RESPONSE.md)
documents the probes, initial failures and the five unchanged samples.
