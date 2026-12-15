# Apple ordering research

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Compiler, Interop
**Author:** Codex
**Date:** 2026-12-15

## Validation

[observed] The resumed parse slice accepts the five inline failure
fixtures and both successful byte sequences. All 48 tests agreed on
three arms. Scratch pairs can be discarded on refusal. The caller owns
the transferred bytes. Base 006 text supplies Rust-compatible UTF-8
and whitespace. The group uses portable lengths per LLP 0041.004.

[observed] In [nine paired 50,000-call batches](oracle/parse-baseline.jsonl)
on this shared Mac the median paired K/Rust ratio was 5.25, range
1.82–10.07. Each array gives elapsed ns then process peak RSS in bytes
(2.74–2.82 MB across arms). The noise arm repeats shipping Rust.
The provisional projection reconstructed Strings from span pairs.
This is weak evidence about allocation and strong reason to keep Rust.

[inferred] The repeated Unicode scans deserve an ASCII fast path after
integration. The slice format suffices. No language change proposed.
The lane brief disallows reviewers, so Astra 6.3, Fable and Neon seats
remain open. All assessments here are the author's.

## Address verification

[observed] The verifier indexes the requested names in K arenas and
fills each slot only once. It compares scalars including replacement
characters on invalid map bytes. The differential now checks exact
diagnostics. The private scratch test covers the two-cell boundary
missed by the original parser mutations. A locally named copy of the
symbols group's Debug transitions supplies Rust string quoting.

[observed] [Eleven pairs per workload](oracle/baseline.json) with the
Rust API projection gave median ratios 3.32 for parse, 2.75 for map
and 3.07 combined. Arrays contain elapsed ns and peak process RSS
in bytes. Ratios include 95% bootstrap intervals and repeated Rust
controls. The comparison links the original module with rustc -O.
The surrounding Swift link and filesystem work are outside this timer.

[inferred] ABI projection and repeated decoding may dominate these
tiny fixtures. Keep the first-address rule and check larger inputs
before considering design changes. No grammar extension needed.

## Private stages

[observed] The K stage tracks collision count, pending identity,
unwritten bytes, cancellation and release. It issues mkdir, exclusive
open, write, flush, close and remove requests. The Rust shim retains
the file handle and allocates process tickets. A rejected completion
does not move the write cursor. Closing after a failed write preserves
the first error. The native replay exercises all 64 collisions and
the late cancel path, including cancellation after close.

[inferred] A completion record is easier to read than indexed words,
but the shared deconstructed format lets the link group consume this
job without ABI changes. No new syntax or compiler change proposed.

## Rust test inputs

[observed] The core graph replay supplies both complete Cargo tree
outputs at run time. Schema fixtures use vendored kernel/schema
routines. Plan replay takes the complete encoded bytes from the
Contract compiler at the exact test boundaries, including the one-byte
source edit, then computes the budget result and error text in K.
The compiler and ledger TOML are Rust test setup. Apple stamp supplies
the plist renderer. The tool fixture owns only projections for canonical
JSON launch and world inputs. It uses base 006 pull, with extra fields
and numeric conversion in the test graph only.

[observed] The Swift host builder, the before-compilation refusal and
the private options construction are outside the ordering surface.
The fixture oracle includes a copy of the private Rust options and
manifest helpers in scratch. It runs the original launch tests as
Rust too. Their success gives no evidence of porting the Swift text
generation. Leave that file partial until those producers are linked.

[inferred] Keep the small helper projections test-only and remove
them as the publication and Swift groups supply the real interfaces.
No language extension needed for these cases.

## Integrated baseline and decision

[observed] The [check.sh bench run](oracle/integrated-baseline.json)
used the complete K archive and optimized Rust with the shipping
order_file.rs module. One process per arm repeats 50,000 calls, including
Rust public value conversion and destruction. The two implementations
share a binary. Each pair alternates the first arm. A third Rust sample
estimates noise. Raw arrays are elapsed nanoseconds and maximum resident
bytes from getrusage on macOS. The columns below show medians over
eleven pairs and a paired 95% percentile bootstrap with 2,000 resamples.

| Workload | K/Rust | Interval | Repeat Rust/Rust | Rust RSS bytes | K RSS bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Parse two symbols | 3.46 | 3.35–3.55 | 1.04 | 2,785,280 | 2,785,280 |
| Check two addresses | 2.87 | 2.69–2.97 | 0.92 | 2,719,744 | 2,736,128 |
| Parse then check | 3.31 | 3.23–3.49 | 1.00 | 2,850,816 | 2,883,584 |

[inferred] Keep Rust. These timings include both the format conversion
and the algorithm. Peak RSS describes the process and does not measure
allocation counts. Neither a complete Swift link nor a large live map
has a timing result. A later optimization pass should separate scalar
decoding, index allocation and the cost of projecting Vec<String> into
bytes and spans. Compare an ASCII path and direct span reuse on that
larger workload before changing the language.

## Checks that initially missed a fault

[observed] The first bypass run stopped with
`ValueError: undetected bypass at_ordering_size`. The parser's own
guard produced the same error. The independent size boundary now tests
the exported size result. K mutations also exposed insufficient checks
for a short span list, name prefixes, a leading blank line, private
directory capacity and filesystem messages. Added small replay cases.
Two equivalent edits are documented in mutation-survivors.tsv.

[observed] The first Wasm log reader expected native CheckIr text and
raised `AttributeError: 'NoneType' object has no attribute 'groups'`.
It now reads both formats and checks the Wasm runtime results.
An early fixture join tried to include unrelated font and asset
selectors and failed with LSR0102 for plan_is_portable_asset_path,
base_ascii_eq and cl_serialize_custom_font_stacks. The fixture join now
includes only the exact helper bodies used by the stamp renderer. The
vendored files remain byte-identical.

[observed] The lead's combined.build joined 207 source files in scratch
from controls, diagnostics, symbols, ordering, selection and seeds.
Lean approved 7,441 of 11,823 sites. All other checks remain at run
time. No shared record changes were necessary. The native production
archive was byte-identical in the standalone rebuild and the Cargo
overlay. Of 60 sampled operator and condition changes, 58 were
refused. The two equivalents are a redundant sign branch on a packed
length and a trailing CR at EOF. The escape transition data had zero
operator sites, so the check separately compares 1,831 transitions
computed from every Unicode scalar by the pinned rustc.

## Repository gate

[observed] The combined npm run check timed out under shared load.
The budget scan passed. The remaining output was

```
caps tests: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
issues: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
4 check(s) failed in 60.04s.
```
