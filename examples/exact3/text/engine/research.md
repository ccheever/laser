# exact-text port study

**Type** Research · **Status** Draft · **Systems** Exact3, Language, Interop  
**Author** Codex · **Date** 2026-12-15

Lane-local companion to [LLP 0042](../../../../llp/0042-parallel-exact3-port.research.md).
The brief confines edits to this crate and leaves Astra 6.3, Fable and Neon
open. No independent assessments or production adoption.

## Predeclared comparisons

Compare the full ordered grapheme offsets of the nonempty text rows in
tests/breaks.txt and a 256-byte ASCII line crossing CRLF. Measure the scan
against an equivalent Rust writer using GraphemeState and preallocated u32
offsets, and the caller including allocation and Vec conversion against
shipping Rust. Check every offset before timing. Alternate order across
21 pairs after warmup, include a second Rust run as a noise control.
Report median paired relative change and the 5th to 17th ordered changes,
a distribution-free interval for the median. Only an upper bound below zero
and no unresolved memory or integration cost could support replacement.
Keep failures and uncertain comparisons. Measure requested allocation
bytes separately from timings. A second workload for UAX 14 uses the same
corpus and rules. No optimization pass until after integration.

## Dependencies and initial findings

[observed] The table assembler transcribes original Unicode 18 ROM into
scratch. Source files under vendor are byte-identical to text/tables, base
snapshot 002 text, layout/api shared and budget, and layout/unit helpers.
No layout substitute is used. Standalone replay joins record calls. The
native sibling probe imports 78 declarations from shared.lsrk. LSR0203
still prevents passing TeWork from work.lsrk to grapheme.lsrk as a record.
The compiler upgrade removes the need to duplicate declarations in native
scalar consumers. No proposal beyond the existing record import research.

[observed] The first oracle link failed with "Unknown attribute kind (105)"
when the system linker read Rust bitcode. Matching thin LTO and codegen
units to the pinned release profile fixed the link. The first capacity
mutation survived with "passed":2,"failed":0 because the two-byte input
filled both slots and refused only its terminator. Added a three-byte case
to exercise the distinct mid-chunk refusal. No expected value changed.

## Graphemes and work

[observed] See [initial paired data](grapheme-baseline.json). On this
shared Arm64 host K was slower on all four workloads. These numbers are
paired percent changes (5th, median, 17th). The 257-byte control puts LF
at byte 256. The last two columns count peak live requested heap bytes
above the pre-call baseline. They exclude inputs and preallocated output.

| Workload | K vs Rust | Rust control median | Rust bytes | K path bytes |
|---|---|---|---|---|
| 271 corpus rows, borrowed | +30.58 / +31.71 / +50.40 | +0.32 | 0 | 0 |
| Corpus, allocated | +26.88 / +28.35 / +42.71 | +3.26 | 24576 | 36380 |
| ASCII, borrowed | +38.19 / +46.13 / +65.38 | +0.18 | 0 | 0 |
| ASCII, allocated | +333.04 / +344.31 / +462.65 | +0.51 | 2064 | 3088 |

[observed] The Rust control is noisy. K validates the mixed string and
decodes it again. The Rust adapter currently stages u32 offsets and widens
to usize for the returned Vec. Rust owns those two allocations and drops
unpublished buffers on cancellation. That gap matters especially on ASCII.
The K writer allocates no heap, tracks the published prefix, accounts for
a chunk before suspension and keeps that charge on retry. The reference
Rust private modules are compiled separately to observe polls and credit.
The 30 traces cover initial steps 0, 1, 127, 254 and 255. The first
integrated link failed with E0463, "can't find crate for exact_text".
The transitive dependency needed a Rust dependency search path as well as
the native archive path. Adding that path preserved forbid(unsafe_code)
and all original tests. 81 engine tests and three balance tests passed.

[inferred] Use a K-owned storage path for an integrated session and a
single borrowed conversion boundary where Rust needs a Vec. Retain
the syntax. Further timing work belongs to the integrated pass. The
current evidence does not measure text layout latency or prove parity.
