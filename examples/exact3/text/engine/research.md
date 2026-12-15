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
