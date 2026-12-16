# Scene text, third independent audit

The reviewer confirmed all five complete rows and reported two gaps at
9103dc16d5. There was no divergent answer or accepted reviewer mutation.
The scope and earlier fixes are in [round one](AUDIT-RESPONSE-6.md) and
[round two](AUDIT-RESPONSE-7.md).

## R3-F1. Vendored command diagnostics

Before the refresh, the unedited check stopped at the sibling comparison
in oracle/check.py with
`AssertionError: vendor/game/core/content/oracle/adapter/command_value.rs`.
Commit 370d749233 copies that file verbatim from game/core/content at
the merged revision 31a620780c. Its grow function caps the diagnostic
buffer at u32::MAX. I did not allocate a multi-GiB command diagnostic.

The gate compares each vendored game file to the checked-out sibling
and every base file to the latest numbered snapshot. All seven base
files already matched 007. The receipt records their hashes. This catches
future sibling drift at check time. A later integration can still require
another refresh. The check never silently repairs a game dependency.

## R3-F2. Parser window

The [parse.rs row](coverage.csv) now records both limitations of Tree::read.
A token count greater than u32::MAX or a concatenated token pool of
4 GiB or more fails conversion to a K slice. The integrated parser
then reports "an unavailable parse result" where Rust could still
answer. This is a documented restriction. The tests exercise
representable inputs and frame boundaries. I did not construct a
multi-GiB parser pool or more than u32::MAX tokens. The optional
over4g comparison from round two concerns lexer offsets only.

## Verification before extending the partial rows

I checked out 370d749233 in a fresh local clone containing the crate,
its sibling inputs and base. On macOS arm64 with K 3214567e49 and
rustc 1.100.1, the unedited check passed. The K-only build also passed
with RUST_TREE unset. The native build approved 1,966 of 3,223 sites.
All 903 Wasm path answers matched. The run compared 15 million generated
inputs and 10,135 saved records in 19 families. All 94 tests passed on
optimized native, sanitized native and Pilot. All 82 directed mutations
ran again and were refused. Both kinds of runtime control failed as
expected for all 92 entries. Scene text passed 211 tests with two ignored
for release. Both passed separately on the first attempt. Lantern Isle
passed 11. The paired path benchmark also passed.

The release gate still fails after three consecutive misses of the stock
checker_bars assertion. It retries no other failure. The directed mutation
receipt covers the compiler, joined K, vendors, test sources, generators
of the K harness and vector data. The Rust probes and adapter fragments
outside vendor do not participate in the paired K run. The full check
builds and exercises them anew regardless of the directed receipt.

## Follow-up on the partial description row

The K control iterator and metadata formatter changed the last stock
caller of resident::q. The first extended check passed both stock
suites but correctly failed the required-entry gate for st_quote.
I retained that requirement and added a temporary private Rust consumer
of opt and q. It distinguishes absent and empty strings and checks
quotes, backslashes, Unicode, control escapes and buffer growth.
A second private consumer checks which values of a nested record
are authored and which come from a default. Both run against the
original source and the mixed adapter. See [the follow-up](research.md#third-audit-and-the-description-controls)
for the new vectors, the single sampled survivor and its refusing test.

The unedited [final check](evidence.json) at 22f9e9aef8 passed with
2,035 of 3,296 Lean sites approved, 903 matching Wasm answers, 16 million
generated inputs, 10,295 saved rows, 97 three-arm tests and 85 directed
refusals. The stock suites passed 211 and 11 cases. Both release tests
passed on the first attempt. Five private cases passed before and after
integration and all 96 bindings had both runtime controls. The original
five complete claims stand. The additional describe.rs work remains partial.
