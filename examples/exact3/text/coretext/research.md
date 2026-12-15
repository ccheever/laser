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

## Shaping

[observed] The layout API validation, paragraph storage and shared
records, layout units, text engine whitespace and shared records, and
typeset paragraph protocol and types are vendored verbatim. The join
removes two import lines from the build stream. Layout records have
nested fields and floats beyond the sibling import subset. There is
no private fork of a shared type. The typeset trait and its callback
remain Rust at the host boundary. No local stand-in is used.

[observed] Shaping uses the layout validator. A single K predicate for
a cut handles Thai marks and barriers, hyphens, CJK and spaces. The first
pass requests sorted unique missing bounding rectangles. A second pass
over the same glyphs observes the updated cache. This recomputes candidate
cuts. The Rust adapter still copies the run into scalar lanes and owns
CF extraction. The native scalar comparison covers every Unicode scalar,
the portable replay checks both ends of each constant range. Geometry
vectors use actual system face runs with perturbed widths.

## Word cache

[observed] The directory, packed 64-byte keys, probes, safe upgrades,
8192-entry eviction, lookup and batch selection now run in K. Each insert
asks for a storage length before publication. Rust lends the array and
keeps payloads in slot order. The directory has a 64 KiB initial index,
then 88 bytes per word before glyph payloads. The first bucket scan is
linear. A K arena owner could improve the interface, but the generated
Rust bindings cannot pass an arena across calls. The native trace checks
8213 operations against the unmodified WordCache including a full clear.
The portable vector checks the first 16, plus refusal and retry tests.

## Font selection and line breaking

[observed] K selects weighted ranges, expands compact and styled names,
checks normalized family matches and emits generic candidates. Forty
requests observed the generic cache slot and resolved PostScript name.
They reached the installed first candidate where one exists. Fallback
candidates are weaker evidence. Rust retains the catalogue and handles.

[observed] The reference wrap function yielded 380 answers covering all
360 primary combinations plus mixed-style and secondary refusals. Unit
conversion includes non-finite values and rounding boundaries. K also
takes line starts, Core Text suggestions, advances and exclusion results
and returns requests and decisions. Paragraph preparation, discretionary
hyphenation, tab overflow and glyph placement still run in Rust.

[observed] The harvest cursor now tracks byte, glyph, cluster, previous
failure and the candidate being measured. The K driver resumes after the
host supplies a missing overhang. It retains earlier published words on
a later space mismatch. Assembly produces an ordered sequence of payload
slots and cluster bases, then K rebases the host's glyph rows. The fallback
window search in K distinguishes a consumed run from a certified slice.
It validates both adjacent clusters before requesting a bound. Window
retention and the learned cascade still run in Rust.

[observed] The seeded UTF-8 generator produced 566095 valid strings and
433905 malformed ones. It compares both arrays and two sampled conversions
on valid input and rejects malformed inputs before publication. The three
portable arms now include cache-limit, previously measured overhang and
name-normalization regressions. The fault runner derives single-function
variants from K, redirects a copy of the vector test to each and requires
both the original success and the changed test's failure. This supplements
the separate kmutate samples. The suite alone cannot establish that every
branch has been exercised.
