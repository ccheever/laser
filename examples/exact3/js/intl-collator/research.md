The original inline test rejects an invalid magic header. K checks the header and maps errors from the shared catalogue decoder. The catalogue and base snapshot 005 are vendored unchanged. The shared catalogue now parses and canonicalizes locale keys. The unchanged copy of intl-pack/tags.lsrk supplies jp_parse and jp_locale_error. Validation precedes sorting because a duplicate variant, even inside a transformed extension, takes precedence over a later missing value. The canonical key drops private, transformed and other extensions. It sorts variants, attributes and keywords and retains the first occurrence of a keyword. The FIFO holds 64 slots. A cache hit preserves insertion order. A miss checks the marker requirements and available storage before evicting. There is no Rust ICU call inside the adapter.

The index points into caller-owned immutable bytes. Local K code reads the ICU4X 2.4 provider records, walks compact code point tries and UTF-16 context tries, decomposes and orders Unicode scalars, and compares levels. The metadata controls which optional records to load. Reordering applies the lead-byte table and split ranges. The comparison handles upper-first, reversed secondary weights, variable primaries, Unicode decimal runs and context-dependent contractions. Numeric segments consume at most 254 digits and use compact primaries through 1,042,489, then encoded digit pairs. The new comparison cases cover the segment boundary, implicit primaries, Lithuanian dot suppression and a Swedish suffix separated by a lower-class mark. The suffix matcher rotates candidates past unblocked marks and restores the original order after a mismatch. Physical allocation of byte, index, state and comparison buffers remains in the adapter. A growing key buffer retries the request.

## Evidence and limits

The 1,504 native and Wasm traces cover the direct collator calls in the dependent tests, all four strengths, seeded numeric pairs, failed tags, eviction, canonicalization, script reordering, Canadian French accents, Hungarian contractions, decomposed supplementary scalars and mixed-script digits. Each trace records order or error and both counters. Native compares exact error text. Wasm checks the category of failed tags. Native also checks the exact outcome and both counters for nine missing markers, an odd root index and 12 other changes to the provider bytes.

The 37 portable tests use a reduced window of real trie data to fit Pilot. They include malformed blobs, marker diagnostics and FIFO capacity refusal. The 16 private boundary cases additionally inspect unpublished states, the low and high words of counters, exact buffer sizes, digit segments, individual comparison weights, skipped marks and trie fields. JC_WINDOW is the same fixture as the one in the Rust replay. JC_ALT adds extra metadata rows for a valid and a short permutation, a missing attribute and short diacritic tables. JC_CHAIN pairs the packer's two fallback payloads with small synthetic locale rows. These private cases isolate the provider and comparison branches which the valid full catalogue cannot reach. Temporaries in earlier message checks had overlapping mutable borrows. One helper per message now ends each borrow before the next.

Both Lean targets report 872 approved sites and 788 residual checks. Residual checks remain in the binary. The original inline Rust test and the three dependent pack tests run through the native adapter. All 17 hand-seeded three-arm mutations and nine full-data Wasm changes were refused. The mutation copies join just the transitive dependencies of each set of committed vectors. The eight implementation modules with executable mutation sites had 320 changes in total. The types module had none. The tests refused 306 changes. See mutation-survivors.tsv for all 14 equivalent results. One reversed suffix-loop exit originally ran indefinitely. A two-match test now distinguishes it at the first incorrect result.

## Differential misses

The first reduced reader accepted a malformed one-byte u16 index. The K reader now validates vector widths, trie kind, narrow fields and every fast-index block before publishing. The marker identity survives decoding failure and the diagnostic matches Rust byte for byte. The full public reproduction and short K example are in repro. The initial reduced fixture supplied only one of the two empty normalization tables. Stricter loading rejected it in 17 tests. Both fields are present now. Six further damaged-asset differences led to separate errors for absent markers, absent identifiers and invalid table lengths, plus support for empty tailored diacritics and short compression metadata.

Three additional programs compare the Rust and K APIs on the complete unmodified provider. The 748 mixed pairs found a locale error, Chinese script fallback and French accent reversal across U+FFFE. The 32,364-pair run initially found 345 differences. The comparator now masks case bits unless case-first ordering applies, follows a digit's keycap contraction and skips a common prefix when the boundary permits it. The 20,996-pair run explores 19 locale settings at all four strengths. The final runs reported zero differences across these 54,108 comparisons. They are separate from the acceptance test counts.

The evidence covers the pinned ICU data and targeted changes to that data. It does not certify every possible Unicode sequence, future provider schemas or all malformed input combinations. The prefix shortcut uses a conservative boundary test. The adapter reserves scratch in proportion to operand lengths and assumes valid Rust strings. Process allocation failure and 32-bit slice-size exhaustion are untested. No Rust comparator, normalization code or provider lookup remains in the adapter.

## Measurements

The cached numeric benchmark checks identical answers on 5,000 pairs per batch. A K comparison also parses the selected marker views and borrows fresh scratch. The samples include the adapter and K scratch preparation. Combined peak RSS includes process startup.

~~~
5000 cached numeric pairs, Rust ns, K ns
9698226,16184787
11364879,25108020
11334643,23923981
2257099,24077502
11254643,23856609
11134994,23561256
8387517,18305242

peak RSS KiB 3072
~~~
