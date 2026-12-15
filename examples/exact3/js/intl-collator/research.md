The original inline test rejects an invalid magic header. K checks the header and maps errors from the shared catalogue decoder. The catalogue and base snapshot 002 are vendored unchanged. The parser for variants, transformed extensions and Unicode keys is a copy of intl-pack/tags.lsrk. The canonical key drops private, transformed and other extensions. It sorts variants, attributes and keywords and retains the first occurrence of a keyword. The FIFO holds 64 slots. A cache hit preserves insertion order. A miss checks the marker requirements and available storage before evicting. There is no Rust ICU call inside the adapter.

The index points into caller-owned immutable bytes. Local K code reads the ICU4X 2.4 provider records, walks compact code point tries and UTF-16 context tries, decomposes and orders Unicode scalars, and compares levels. The metadata controls which optional records to load. Reordering applies the lead-byte table and split ranges. The comparison handles upper-first, reversed secondary weights, variable primaries, Unicode decimal runs and contiguous contractions. Physical allocation of byte, index, state and comparison buffers remains in the adapter. A growing key buffer retries the request.

The 1,479 native and Wasm comparisons cover the direct collator calls in the dependent tests, all four strengths, seeded numeric pairs, failed tags, eviction, canonicalization, script reordering, Canadian French accents, Hungarian contractions, decomposed supplementary scalars and mixed-script digits. Each trace records order or error and both counters. Native also checks the exact errors and unchanged counters after removing each of nine markers required by the Japanese collator. The Wasm runner checks failure by category for invalid tags. The 34 three-arm tests use an ASCII/Latin window of the real trie for the smaller Pilot budget. They include malformed blobs, marker diagnostics and FIFO capacity refusal. The original inline test and three dependent tests run under the Rust surface. Temporary buffer borrows in the message checks initially overlapped. A function per message scopes each borrow to one call.

Remaining gaps include discontiguous contractions, locale-specific exceptions such as Lithuanian dot handling, full UCA implicit and variable weights, numeric segmentation of very long runs, reverse-secondary segment boundaries and invalid internal provider fields. The generic adapter fallback for malformed marker data differs from detailed ICU diagnostics. This is a partial implementation. The differential corpus does not establish conformance for arbitrary third-party blobs or all Unicode strings.

The cached numeric benchmark checks identical answers on 5,000 pairs per batch. A K comparison also parses the selected marker views and borrows fresh scratch. K was slower in all seven raw pairs. Combined peak RSS includes process startup.

~~~
5000 cached numeric pairs, Rust ns, K ns
2468918,7645483
2824622,9458856
2565743,8104521
3091373,7338813
2501907,6972131
2579104,7039603
2635609,7122828

peak RSS KiB 3072
~~~
