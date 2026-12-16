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
and accounting. The second reviewer subsequently ran the first-round
check unedited on Linux with rustc 1.100.1 and confirmed both skips.
The final round here ran on Apple arm64.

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

## Round 2

**N1 and N2.** Before the repair, the new native comparison saw
Err("invalid flow or storage") for “ ab” where Rust panicked. K replay
also failed against the newly recorded panic outcome. Rust now records
a distinct panic marker. K returns that marker and the index of the cell
whose style was needed. The adapter performs that indexed lookup so
the panic payload agrees with Rust. The comparator catches and compares
the two payloads. The inputs include a leading space, trailing space,
trailing newline, a narrow Pre line starting with space and an internal
space that requires no style. The final four retained mutations remove
the guard, drop either half or change the failure class.

**N4.** The evidence uses K_PIN with LASER_PIN as fallback. The paragraph
counter advances on each seeded trial, including refusals. The current
run observed 512 paragraphs.

**Additional mutations.** I ran kmutate on flow, law, diagnostic,
paragraph, types, printable and the vendored text file. Each trial joins
the copy and runs the committed vectors and K tests in Wasm. For example,

```bash
kmutate "$PWD/law.lsrk" --root "$PWD" --run 'bash oracle/probe.sh'
```

The default samples seeded 200 faults. The two data and record files
had no eligible edits. Of 51 initial survivors, 21 prompted tests for
Unicode bounds, escape codes, ordering, scratch status, empty-source
marks, packet length, leading spaces and an interior hard break. Each
failed when reapplied. One separate diagnostic mutation made binary
search loop forever. I stopped its replay and confirmed that the probe's
ten-second execution timeout rejects it.

[mutation-survivors.tsv](mutation-survivors.tsv) explains all 30 equivalent
edits. One compares distinct keys with an inclusive bound. The other 29
modify functions excluded from the joined module. I compared the joined
decoder and encoder for each of those edits and found identical source.

Simultaneous initial checks shared a Cargo artifact directory. Rustdoc
lost the exact_layout library during that run. Both scripts now isolate
Cargo output by crate below CARGO_TARGET_DIR.

## Round 3 on aa4e82d684

The audit reported no wrong result in the implementation. I reproduced
U12, U3, U11 and U14 separately against the previous replay. Each
passed all 15 crate tests. The revised replay rejects each at runtime.

| Finding | Change and check |
|---|---|
| R1, calling K and discarding its answer | After the integrated suites, reach.py copies their adapter sources and instruments a test copy of the generated bindings. After a real typeset_law success the binding writes “changed law” and returns its length. The public law must return that exact error. The other five paths use distinct changed responses. Six separate builds retain the calls but substitute the stock observation at a different entry each time. All six fail at the expected observation. |
| R2, interior hard break at the first cell | audit.rs records and compares original and merged engine lines for LF followed by ab in Pre and PreLine, and two LFs followed by ab in PreWrap. Width is 64,000 raw. Merged lines get the complete forced-false or forced-true message from stock. Mutation 86 fails. |
| R3, one-byte overlap | This is reachable through public Items::push_text. Append a followed by LF at source 0 and append b at 0, 1, 2 or 3. The first line ends at 2. Stock rejects the two overlaps with their exact source diagnostic and accepts adjacency and a gap. Mutation 87 fails. |
| R4, negative pen tolerance | The Pre engine shapes e followed by U+0301 at width 64,000 raw. Copy glyph 0 to position 1 and offset it from the raw pen 1,024 by each value from −3 through +3. Stock accepts −2 through +2. Mutations 88 and 90 independently close each tolerance boundary and both fail. |
| R5, truncated glyph extent | test_typeset_short_extent calls the exported law on a complete 30-word record, then on each truncation of one through six words. It requires success for the full record and the invalid-packet marker for each short input. Mutation 89 fails. |

The live test also checks a whole skip. evidence.py requires the 18
observed binding calls and matches each effect to a refused substitution.
A scratch adapter that called K and returned the Rust law failed the new
check. A three-call receipt failed independently. The audit's U5 is
equivalent. With exactly 14 header words, both count fields are readable
and the minimum extent of 15 still exceeds the available size. U6 was
already rejected by the native comparison.

The new typeset_opened request consumes the preparation outcome in K.
It directs the host to read or discard, including the borrowed refusal
name. Mutations 91 and 92 cover the failure and request guards. Rust
still services arbitrary trait calls. The 437-line source remains
partial at rung 2. All 12 boundary cases remain replayed at rung 3.
The two Core Text suites passed on this Apple host and were skipped by
name on the reviewer's Linux host.

The stock archive now holds 374 law results, including 17 new records.
The native comparison checked one million generated paragraphs, all 40
audit cases and the existing additional corpus. The 17 crate tests and
two base regressions pass on optimized native, sanitizer, Pilot and Wasm.
Lean approved 272 of 578 sites on each production target. All 92 seeded
changes failed. The refreshed kmutate sample refused 173 of 200, including
132 at the vectors-only stage. See mutation-survivors.tsv for the other
27. The clean vendor bytes match snapshot 007. The check compares them
directly with the newest published tree, independent of the old TSV label.
