# Core Text port study

## UTF-16

[observed] The first slice uses base snapshot 006 text.lsrk unchanged.
The record program consumes the glyph and paragraph TSVs and engine
captures read by fast_path, certify and judge. It compares the two public
arrays and every byte and unit position with Rust, then records the arrays
and sampled queries for the three execution modes. The 419 strings include
empty text, NUL, surrogate pairs and scalar boundaries. This is evidence for
conversion only. It does not replay the containing layout tests.

[observed] [Raw paired samples](oracle/bench.txt) show a loss in all 11
pairs. The two-pass K writer validates and sizes before writing, where
Rust starts with a valid str. Capacity reflects Rust growable buffers
versus caller-preallocated K storage, excluding the adapter's u16 copy.
K writes four bytes per code unit. Neither peak memory nor a speedup
can be inferred from the smaller capacity on this particular sequence.
The machine was shared. The measurement times refill and length
consumption after a full equality pass, excluding index lookup.

[observed] On this Mac the default lld invocation failed to locate system
symbols including bzero and printf. The SDK clang driver in oracle/env.sh
keeps sanitizer flags and omits only the lld override. Cargo's optimized
objects require a matching ThinLTO link.

## Face certificate

[observed] K uses six 1024-word bitmaps for the entire CGGlyph domain,
then three words for decision flags and the two optional IDs. The 49,176
byte loan replaces sparse vectors and two linear membership searches.
The left and right lists are private membership sets. Their insertion
order is not exported. Explicit pair coverage streams through each set
without expanding potentially overlapping ranges. Class-zero values,
an ignored base glyph and the outermost backtrack coverage affect
different proofs. Truncated class indices follow the reference's
comparison with Some(0), which differs from rejecting every short read.

[observed] The harness links the original crate for font data and compiles
its unedited private certify modules beside the observer. Native differential
checks compare every published bit on the fixed vectors and real font tables.
Seeded generated inputs compare acceptance and flags for layout tables, both
the glyph and mask for cmap. They do not compare every bit of a generated
layout set. The K replay reconstructs all public sets on synthetic inputs.
A failed table parse leaves unpublished scratch that the next call clears.
The adapter keeps native CF lifetimes, grows the borrowed overhang storage
and projects the test-only membership views.
