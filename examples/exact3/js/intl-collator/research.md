The original inline test rejects an invalid magic header. K checks the header and maps errors from the shared catalogue decoder. The catalogue and base snapshot 007 are vendored unchanged. The shared catalogue now parses and canonicalizes locale keys. The unchanged copy of intl-pack/tags.lsrk supplies jp_parse and jp_locale_error. Validation precedes sorting because a duplicate variant, even inside a transformed extension, takes precedence over a later missing value. The canonical key drops private, transformed and other extensions. It sorts variants, attributes and keywords and retains the first occurrence of a keyword. The FIFO holds 64 slots. A cache hit preserves insertion order. A miss checks the marker requirements and available storage before evicting. There is no Rust ICU call inside the adapter.

The index points into caller-owned immutable bytes. Local K code reads the ICU4X 2.4 provider records, walks compact code point tries and UTF-16 context tries, decomposes and orders Unicode scalars, and compares levels. The metadata controls which optional records to load. Reordering applies the lead-byte table and split ranges. The comparison handles upper-first, reversed secondary weights, variable primaries, Unicode decimal runs and context-dependent contractions. Numeric segments consume at most 254 digits and use compact primaries through 1,042,489, then encoded digit pairs. The new comparison cases cover the segment boundary, implicit primaries, Lithuanian dot suppression and a Swedish suffix separated by a lower-class mark. The suffix matcher follows multi-scalar trie paths across unblocked marks. It moves only a winning match. Physical allocation of byte, index, state and comparison buffers remains in the adapter. A growing key buffer retries the request.

## Evidence and limits

The 2,341 native and Wasm traces cover the direct collator calls in the dependent tests, all four strengths, seeded numeric pairs, failed tags, eviction, canonicalization, script reordering, Canadian French accents, Hungarian contractions, decomposed supplementary scalars and mixed-script digits. Each trace records order or error and both counters. Native compares exact error text. Wasm checks the category of failed tags. Native also checks the exact outcome and both counters for nine missing markers, an odd root index and 12 other changes to the provider bytes.

The 110 portable tests use a reduced window of real trie data to fit Pilot. They include malformed blobs, marker diagnostics and FIFO capacity refusal. The 15 private boundary cases additionally inspect unpublished states, the low and high words of counters, exact buffer sizes, digit segments, individual comparison weights, skipped marks and trie fields. JC_WINDOW is the same fixture as the one in the Rust replay. JC_ALT adds extra metadata rows for a valid and a short permutation, a missing attribute and short diacritic tables. JC_CHAIN pairs the packer's two fallback payloads with small synthetic locale rows. These private cases isolate the provider and comparison branches which the valid full catalogue cannot reach. Temporaries in earlier message checks had overlapping mutable borrows. One helper per message now ends each borrow before the next.

The original inline Rust test and the three dependent pack tests run through the native adapter. All 40 hand-seeded three-arm mutations and nine full-data Wasm changes were refused. The mutation copies join just the transitive dependencies of each set of committed vectors. The eight implementation modules with executable mutation sites had 320 changes in total. The types module had none. The tests refused 308 changes. See mutation-survivors.tsv for the 12 individual equivalence arguments. One reversed suffix-loop exit originally ran indefinitely. A two-match test now distinguishes it at the first incorrect result.

## Differential misses

The first reduced reader accepted a malformed one-byte u16 index. The K reader now validates vector widths, trie kind, narrow fields and every fast-index block before publishing. The marker identity survives decoding failure and the diagnostic matches Rust byte for byte. The full public reproduction and short K example are in repro. The initial reduced fixture supplied only one of the two empty normalization tables. Stricter loading rejected it in 17 tests. Both fields are present now. Six further damaged-asset differences led to separate errors for absent markers, absent identifiers and invalid table lengths, plus support for empty tailored diacritics and short compression metadata.

Three additional programs compare the Rust and K APIs on the complete unmodified provider. The 748 mixed pairs found a locale error, Chinese script fallback and French accent reversal across U+FFFE. The 32,364-pair run initially found 345 differences. The comparator now masks case bits unless case-first ordering applies, follows a digit's keycap contraction and skips a common prefix when the boundary permits it. The 20,996-pair run explores 19 locale settings at all four strengths. The final runs reported zero differences across these 54,108 comparisons. They are separate from the acceptance test counts.

The evidence covers the pinned ICU data and targeted changes to that data. It does not certify every possible Unicode sequence, future provider schemas or all malformed input combinations. The prefix shortcut uses a conservative boundary test. The adapter starts with small buffers and grows one at a time on request from K. It assumes valid Rust strings. Process allocation failure and 32-bit slice-size exhaustion are untested. No Rust comparator, normalization code or provider lookup remains in the adapter.

## Generated comparisons and runtime checks

A million generated EXICU02 inputs found 149 differences in the first run. For wire 11215 Rust reported a bad Option discriminant while K reported end of buffer. A host-width marker count above u32::MAX caused the shared decoder to refuse before examining the available rows. A local wide scan fixed that earlier failure. The refreshed shared catalogue now visits those rows, so the local copy was removed. Six committed Rust examples cover invalid discriminants, booleans and UTF-8 with wide counts. A complete invalid marker distinguishes the Option guard independently of end-of-buffer. A second mutation targets the shared sequence guard.

The audit exposed valid Chinese and Canadian French comparisons missed by the first million pairs. Before changing K, 300 of 768 new comparisons disagreed. The failures involved a partial trie path across skipped marks and Canadian French secondary comparison after a shared prefix. See AUDIT-RESPONSE.md for inputs and corrections. The current generator compares 5,235,240 outcomes and both cache counters, including the original million, a sweep of Chinese and Cantonese combinations, a second million mixed strings, a million extension tags, a million tags from the BCP 47 grammar, a million repeated-key and variant cases, three long UTF-8 diagnostic cases, 10,000 longer pairs, the scaling examples and a 128 MiB common prefix. An independent example exercises five adapter entries with a bypass and a changed K result per entry on thirteen traces. No adapter derives a serde implementation.

The second audit identified a shared validation error for other extensions. All seven new failures reproduced before changing the parser. The expanded public checks now cover this class and compare both cache counters. Long runs of combining marks exposed a separate performance problem. The scale experiment below measures the revised ordering and early primary comparison.

The third audit found collisions in the shared validator between extension digits and letters 64 ASCII codes apart. The unmodified K rejected the reported case en-3-jM-s-h4 and 25 more new cases failed. The revised parser is identical to the packer copy. The million additional BCP 47 cases cover all ordered pairs of singletons and compare order, errors and both counters. The main K suite now directly checks both scratch cutoffs, decomposition before a decisive leading weight and class-230 stability. Of the 404,783 tags accepted by the parser, 404,780 produced an order. Cases 319491, 422488 and 653354 selected phonebook collation in vi or ee. Both implementations reported missing CollationDiacriticsV1 data in all three cases. The coordinator has reserved the coverage decision for a freeze check.

A forced cache miss starting at u64::MAX initially trapped in the high word increment. K now wraps both words. jc_prepare_host defers publication of a wrapped zero until the host applies the same Rust addition with its actual overflow settings. In checked builds the panic occurs after insertion, leaving one live slot and the old count. A second request hits that slot. In unchecked builds jc_rollover commits the zero. The test seeds the internal state and compares with the original Rust increment under four compiler settings. It does not construct 2^64 collators. The refreshed cache sweep initially missed numeric mode and secondary direction. The replay now includes numeric and nonnumeric order vectors and opposing acute accents.

## Verification after the Darwin audit

On Linux x86-64, compiler 3214567e and rustc 1.100.1, all 110 vector tests and 15 extra ABI cases passed on native O3, native ASan/UBSan, Pilot and Wasm. Native64 and Wasm32 each had 937 approved sites and 884 residual runtime checks. One crate test and all three pack tests passed. The separate rollover check covered the four independent settings of overflow checks and debug assertions. See evidence.json for the commands, digests and counts.

Across 13 public traces the check rejected 65 early returns, observed 78 changed K answers and detected 65 substitutions of stock Rust answers. The audit executable selects one method per process. These are sample paths. The original Rust tests run before any instrumentation.

The full check from a Git archive took 367 seconds with a previously populated Cargo target. The earlier cold run of this crate took 807 seconds before the final test and generator additions. Each check compiles isolated changed functions and their callers together and requires the designated failing witnesses. Private K inputs and logs for the separate kmutate sweeps are identified in mutation-pins.tsv. The timings apply to this shared Linux machine. We could not repeat the Darwin load.

### Long inputs

The second audit timed runs of 32,000 marks at 112 seconds for zh and 182 seconds for en. A stable scatter now processes a long disordered run in a fixed number of passes. The prefix workload starts with two different non-ignorable primary weights. The fast path can decide those before expanding either tail. The table shows one run per size on this shared host. Startup and scheduling noise affect the samples. No claim is made for worst-case scaling of arbitrary contraction tries.

~~~text
locale,workload,count,Rust ns,K ns
zh,marks,1000,132629,2166232
zh,marks,2000,202574,1184579
zh,marks,4000,696346,2383027
zh,marks,8000,851258,3888858
zh,marks,16000,1966772,8998508
zh,marks,32000,4010871,18912501
zh,prefix,4194304,10525,13421
en,marks,1000,81983,389745
en,marks,2000,151407,1451860
en,marks,4000,288013,1489726
en,marks,8000,624798,3104941
en,marks,16000,1271839,6178946
en,marks,32000,5426727,17474974
en,prefix,4194304,11608,11798
~~~

## Native catalogue ownership on 3214567e

JcCatalogue retains the decoded provider index in an arena, 836 words of formatter and FIFO state, canonical key bytes, the pending slot and the next buffer request. K selects the numeric option, prepares the formatter and attempts comparison in one turn. On short temporary storage the adapter resizes exactly the loan requested by K. Retries reuse the selected slot. The adapter applies the host overflow setting to a checked addition when requested. An unwind preserves the published formatter and original build count. The portable interface still accepts caller storage.

An initial attempt to lend a retained byte arena directly to the shared readers failed with LSR1003. See repro/borrow.lsrk. The host retains one immutable provider box (1,101,791 bytes for the full input). Copying it for each comparison would dominate short inputs. Word arenas cannot be lent as slices either. The owner clears the loan after constructing its private index and writes it back to scratch on every call. The test deliberately fills that loan with invalid offsets. The time to restore the index and keys is linear in their size. The host never looks up an entry. The existing freeze review and the immutable backing loan keep the row partial.

The first sample failed on case 1 with tag sv-CN-57aa32bc-u-kn. Rust returned Less with two builds and two live entries. K reported status 1031 with one of each. Arena.fill had erased prior keys. Pushing new bytes fixed 1,000 opens and 2,228,340 reduced comparisons. After moving the index too, a second reduced run passed 1,000 opens and 7,356 comparisons. The first owner sweep refused 29 faults of 40. Added both operand length orders, clamp cases at u32::MAX, invalid slot boundaries and poisoned scratch. The final sweep refused 35 of 40. Each surviving change is explained in mutation-survivors.tsv. The extra three-arm fixture has 66 K lines.

The additional probe, further and tailorings runs found zero differences in 54,108 comparisons. The malformed-index probe returned 0, 901 and 150. The 32,000-mark case took 17.16 ms for zh and 20.25 ms for en in K. The prefix case with 4,194,304 CJK scalars took 13.83 and 12.03 microseconds. These are single samples.

The full check on Linux took 325 seconds after the 424-second cold control. The native owner had 962 Lean approvals and 898 residual sites. The portable Wasm build had 938 and 885. The generated inputs matched Rust on one million opens and 5,235,240 comparisons. All 125 portable cases and the new three-arm owner fixture passed. The check refused 40 portable edits, the owner's numeric-bit edit and nine Wasm edits. It passed all four counter profiles, the crate's own test, three pack tests and all 2,341 full-data comparisons on each target. The audit detected 65 bypasses, 78 altered answers and 65 stock substitutions.

## Measurements after the ownership changes

The seven alternating release pairs from `./check.sh bench` on Linux x86-64 gave a median of 2,567,173 ns for Rust and 7,398,765 ns for K. The combined process peak in wait4 was 23,040 KiB. This may include launcher memory and cannot attribute peak usage to either side. Shared load varied between samples. Times below are in nanoseconds, Rust then K.

~~~text
3511791,8331875
2563888,7675690
3073854,7398765
2567173,7147628
2559762,7488169
2547934,7106687
2671920,7237283
~~~

## Earlier measurements

Seven alternating optimized pairs from `./check.sh bench` on a shared host. Median Rust time was 3,184,551 ns and median K time was 8,614,352 ns. The process checks agreement. A direct run under GNU time peaked at 3,072 KiB for the combined binary. The wait4 value below can include the launcher before exec. Neither separates the two implementations.

~~~text
5000 cached numeric pairs, Rust ns, K ns
3184551,8734823
4939015,6526077
2704640,7081811
2596368,5633367
2495586,30686787
5630712,8614352
5501449,10735896

peak RSS KiB 23040
~~~
