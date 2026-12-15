The original inline test rejects an invalid magic header. K checks the header and maps errors from the shared catalogue decoder. The catalogue and base snapshot 005 are vendored unchanged. The shared catalogue now parses and canonicalizes locale keys. The unchanged copy of intl-pack/tags.lsrk supplies jp_parse and jp_locale_error. Validation precedes sorting because a duplicate variant, even inside a transformed extension, takes precedence over a later missing value. The canonical key drops private, transformed and other extensions. It sorts variants, attributes and keywords and retains the first occurrence of a keyword. The FIFO holds 64 slots. A cache hit preserves insertion order. A miss checks the marker requirements and available storage before evicting. There is no Rust ICU call inside the adapter.

The index points into caller-owned immutable bytes. Local K code reads the ICU4X 2.4 provider records, walks compact code point tries and UTF-16 context tries, decomposes and orders Unicode scalars, and compares levels. The metadata controls which optional records to load. Reordering applies the lead-byte table and split ranges. The comparison handles upper-first, reversed secondary weights, variable primaries, Unicode decimal runs and context-dependent contractions. Numeric segments consume at most 254 digits and use compact primaries through 1,042,489, then encoded digit pairs. The new comparison cases cover the segment boundary, implicit primaries, Lithuanian dot suppression and a Swedish suffix separated by a lower-class mark. The suffix matcher rotates candidates past unblocked marks and restores the original order after a mismatch. Physical allocation of byte, index, state and comparison buffers remains in the adapter. A growing key buffer retries the request.

## Evidence and limits

The 1,504 native and Wasm traces cover the direct collator calls in the dependent tests, all four strengths, seeded numeric pairs, failed tags, eviction, canonicalization, script reordering, Canadian French accents, Hungarian contractions, decomposed supplementary scalars and mixed-script digits. Each trace records order or error and both counters. Native compares exact error text. Wasm checks the category of failed tags. Native also checks the exact outcome and both counters for nine missing markers, an odd root index and 12 other changes to the provider bytes.

The 37 portable tests use a reduced window of real trie data to fit Pilot. They include malformed blobs, marker diagnostics and FIFO capacity refusal. The 16 private boundary cases additionally inspect unpublished states, the low and high words of counters, exact buffer sizes, digit segments, individual comparison weights, skipped marks and trie fields. JC_WINDOW is the same fixture as the one in the Rust replay. JC_ALT adds extra metadata rows for a valid and a short permutation, a missing attribute and short diacritic tables. JC_CHAIN pairs the packer's two fallback payloads with small synthetic locale rows. These private cases isolate the provider and comparison branches which the valid full catalogue cannot reach. Temporaries in earlier message checks had overlapping mutable borrows. One helper per message now ends each borrow before the next.

Both Lean targets report 885 approved sites and 789 residual checks. Residual checks remain in the binary. The original inline Rust test and the three dependent pack tests run through the native adapter. All 18 hand-seeded three-arm mutations and nine full-data Wasm changes were refused. The mutation copies join just the transitive dependencies of each set of committed vectors. The eight implementation modules with executable mutation sites had 320 changes in total. The types module had none. The tests refused 306 changes. See mutation-survivors.tsv for all 14 equivalent results. One reversed suffix-loop exit originally ran indefinitely. A two-match test now distinguishes it at the first incorrect result.

## Differential misses

The first reduced reader accepted a malformed one-byte u16 index. The K reader now validates vector widths, trie kind, narrow fields and every fast-index block before publishing. The marker identity survives decoding failure and the diagnostic matches Rust byte for byte. The full public reproduction and short K example are in repro. The initial reduced fixture supplied only one of the two empty normalization tables. Stricter loading rejected it in 17 tests. Both fields are present now. Six further damaged-asset differences led to separate errors for absent markers, absent identifiers and invalid table lengths, plus support for empty tailored diacritics and short compression metadata.

Three additional programs compare the Rust and K APIs on the complete unmodified provider. The 748 mixed pairs found a locale error, Chinese script fallback and French accent reversal across U+FFFE. The 32,364-pair run initially found 345 differences. The comparator now masks case bits unless case-first ordering applies, follows a digit's keycap contraction and skips a common prefix when the boundary permits it. The 20,996-pair run explores 19 locale settings at all four strengths. The final runs reported zero differences across these 54,108 comparisons. They are separate from the acceptance test counts.

The evidence covers the pinned ICU data and targeted changes to that data. It does not certify every possible Unicode sequence, future provider schemas or all malformed input combinations. The prefix shortcut uses a conservative boundary test. The adapter reserves scratch in proportion to operand lengths and assumes valid Rust strings. Process allocation failure and 32-bit slice-size exhaustion are untested. No Rust comparator, normalization code or provider lookup remains in the adapter.

## Generated comparisons and runtime checks

A million generated EXICU02 inputs found 149 differences in the first run. For wire 11215 Rust reported a bad Option discriminant while K reported end of buffer. A host-width marker count above u32::MAX caused the shared decoder to refuse before examining the available rows. On truncation, jc_frame_failure now scans that prefix with wide counters and sticky field errors. The input byte length bounds each loop. Six committed Rust examples cover invalid discriminants, booleans and UTF-8 with wide counts. A truncated invalid Option still failed through the wide diagnostic path when the main guard was weakened. A complete invalid marker with the same tag now distinguishes the main guard. A separate mutation targets the diagnostic guard. The earlier guard mutation that looped on an existing error now terminates. The tests also check metadata preservation and distinguish allowed short tailored diacritics from a short root table.

A second million generated comparisons use all four strengths and include composed and decomposed strings, digit segments through 255 positions, invalid tags, controls and supplementary characters. Each result includes cache length and formatter builds. An independent example exercises five adapter entries with one bypass at a time. No adapter derives a serde implementation.

## Measurements

The cached numeric benchmark checks identical answers on 5,000 pairs per batch. A K comparison also parses the selected marker views and borrows fresh scratch. The samples include the adapter and K scratch preparation. Combined peak RSS includes process startup.

~~~
5000 cached numeric pairs, Rust ns, K ns
2766944,6579367
2574044,6816543
2673794,6589352
2514765,6571756
2366253,6072096
2510689,6000578
2498491,5988381

peak RSS KiB 21504
~~~

The line above reports wait4 for the child launched from Python. It can include the launcher's pre-exec memory high-water mark. A separate direct Linux time run of the same benchmark binary measured 3,072 KiB peak RSS for both implementations together.
