# Typeset audit response

The source row is **partial at rung 2**. The boundary tests retain their
separate replay and integration row. See [coverage.csv](coverage.csv),
[evidence.json](evidence.json) and [the timing results](research.md).

## T1 and T3. Adapter results

Before changing the adapter, I compared the stock law with the old
adapter on the inputs in [audit.rs](oracle/audit.rs). All ten wide
edits returned Ok from the adapter and an error from Rust. The empty
styles case panicked in pack.rs while Rust returned Ok.

The ordinary packet stays compact. A second plane retains high words
for wide line byte and source bounds, glyph source bounds, interval
bytes and sources, and glyph counts before intervals. K validates them
in law order, sorts intervals by full byte and writes full decimal
positions. Buffer lengths and flow coordinates use checked conversions.
The style projection uses a missing-mode sentinel. K consults it where
the whitespace rules require a style. The comparison includes “ab”
with no styles, ten single-field edits, an interval at usize::MAX
with a bad pen and two intervals with reversed full-width keys. The
same cases run in the stock recorder and all K replay builds.

## T2. Unicode data

I extracted the entire table with rustc 1.100.1, Unicode 18.0.0.
All six audit characters agreed with the old K table under that pin.
The pinned Rust escapes U+115F, U+1160, U+3164 and U+FFA0 and prints
U+FF9E and U+FF9F literally. Across all scalars the old table disagreed
on 12,970 other escape decisions. The committed replacement is the
pinned generator's output.

The check records rustc -Vv, verifies the committed table digest and
requires a byte match when running the pinned compiler. On another
compiler it reports whether the host differs. The live comparator
checks seven pinned missing-glyph messages, including U+0558, and
reports host differences. Rust 1.100.1 matched all seven. A separate
run with 1.99.1 reported the expected difference at U+0558 and reproduced
both vector and object archives. The auditor's 1.93.1 was unavailable.

## T4 and T9. Portable checks and evidence

Both checks resolve their own source directory, use the environment
for tools, trees and output directories, and offer a k-only mode.
I ran that mode in a separate copy with no Rust sources or RUST_TREE.
The actual executables and Rust inputs are identified by SHA-256.
Revision declarations are separate from observed Git revisions.
The reference copy here has no Git metadata. The mutation check
requires one runtime rejection per planned ID. The evidence writer
reads executed commands, pass counts and explicit skips from logs.

The Core Text targets run only for an Apple target. I exercised the
dispatch using rustc's x86_64-unknown-linux-gnu configuration and the
macOS boundary binary. The evidence parser counted the 12 boundary
passes and listed two Apple targets as not run. This checks selection
and accounting. A full Linux execution still needs a Linux host.

## T5. Ownership

K owns the law, diagnostic formatting, request order, handle slots and
binary indent calculation. Rust retains the next_line polling loop and
rest collection loop, the traits, the shaper reference, Prepared, LineJob,
Line objects and returned Vec, refusal variants and names, indent variant
selection and authored-percentage resolution, and projection of flow
tags, style modes and cell sources. The external engine prepares, shapes
and constructs lines. These responsibilities keep lib.rs partial.

## T6 and T8. Mutation coverage

The first 46 retained trials are followed by all 16 surviving audit edits.
Each edited module must build and fail an exported Wasm test at runtime.

| Audit mutations | Retained check |
|---|---|
| 1–4 | Two tabs push the pen above i32::MAX. Glyphless U+2060 and U+009F, plus reversed clusters with U+FB1D, exercise exact bounds. |
| 7, 12 | A negative baseline and a shifted line with an interval at a different baseline. |
| 8, 9, 14–16 | Rewind during a poll, unknown indent kind 4, each zero handle independently, premature start and unsolicited reply. |
| 10, 11 | One-word scratch for a glyph and a packet with trailing data. |
| 17 | Direct visibility check at the first isolate U+2066. Engine flows usually classify it as a bidi control. |
| 19, 20 | Real inline box edges with a retained leading space, an atomic inline and an empty inline. The recorder uses Items::push and the stock engine. |

Additional tests cover stable ties, short range scratch, wide-key sorting,
negative saturation and invalid reader and collection transitions. An
initial odd-plane mutation survived because the malformed packet also
had a truncated line. An otherwise empty nine-word packet isolates the
length check.

## T7. Sorting

The two ordering passes now use heapsort with original order as the tie
breaker, a linear ordered-input check and O(n log n) worst-case work.
They reuse the third scratch word for cluster coverage. The native
comparison checks 20,000 and 60,000 reversed Hebrew glyphs and 20,000
Latin glyphs. The 60,000-glyph release sample took 9,452 microseconds
through the K adapter and 1,153 in Rust on this Apple arm64 host.
