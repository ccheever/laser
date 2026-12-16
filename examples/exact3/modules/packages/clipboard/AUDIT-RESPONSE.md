# Clipboard audit response

## Follow-up review of 4a730bc0a

The Linux reviewer confirmed all ten coverage rows and reported three
gaps in the checks. The original implementation matched Rust on every
reported input. No clipboard implementation or coverage row changed.

### F1 · Transferring a two-child successor’s expiry

The old tracker replay passed all four cases when the successor’s high
expiry word was discarded. The new stock traces insert m, a and z, then
discard m. In the reviewer’s example z survives a sweep at 5 and again at
2^32 − 1. It expires at 2^32. Other traces check the reverse high-word
transition and the maximum u64 deadline. Each step compares the ordered
paths. The reviewer’s M5 edit now fails three fixed replays.

### F2 · PNG payload ending one byte early

All 68 previous fixed PNG replays passed M1. Three new IHDR cases have
room for zero data bytes and declare lengths of zero, one and two.
Length zero reaches CRC validation. One and two yield TruncatedChunk.
A second pair checks a complete final chunk and that chunk shortened by
one byte. Allowing one extra byte now fails two fixed replays with a
bounds trap. Both M1 and M5 are in the named mutation list.

### F3 · A partial Rust CRC fallback

I reproduced the false positive by returning the stock Rust CRC above
64 bytes. The old gate reported all 47 entries refused even with this
change. The new gate uses a separate Rust test for every CRC input from
the stock oracle. Each must call K in the baseline and fail individually
when K is skipped. A short-input failure cannot mask a long-input success.
The corpus includes 63, 64, 65 and 66 bytes and extends to 4,097 bytes.
Both variants of the fault run as controls at 64 and 65 bytes. The test
at 64 must still fail with K skipped. At 65 the gate identifies either
a missing K call or a returned Rust answer despite the bypass.
I also applied each edit to the disposable adapter outside the built-in
controls. Both checks exited unsuccessfully on a 256-byte vector. The
direct fallback reported a missing call. Calling K first and throwing
its answer away reported an accepted bypass.

### Verification on Update 7

The [full run](evidence.json) used compiler 3214567e and Base 007.
All 13 vendor files match their upstream copies. Lean approved 645 sites
and kept 399 checks. All 361 replays passed in each of four modes and
all 52 named mutations failed tests. The six million generated comparisons
matched Rust. Each of the three package runs passed 33 tests. Both registry
runs passed 42 and ignored 23. Skipping any of the 47 clipboard entries
or any of the 31 isolated CRC inputs caused a test failure.

The [sample](oracle/kmutate.tsv) covers 17 K files. I repeated the 82
edits for CRC, PNG and tracker on the new corpus. The 420 edits for the
other 14 files retain their original pin. Overall, 494 changes were
refused and [eight were equivalent](mutation-survivors.tsv). Each Laser
test report must identify the intended file, finish the entry and account
for every test. The [ten coverage rows](coverage.csv) remain at rung 3.

## Earlier reviews through Update 5

Both reviews refuted the earlier checkpoint. The first corrective commit
refreshed Base and lowered the five disputed implementation rows to partial.
The original Rust package, tests and registry remain unchanged.

### Path identity and order · F1 in both reports

The previous adapter wrote a zero byte after each component. A legal byte
in a Unix name could therefore look like a separator or another component
tag. Commit b7d10e6df added the stock answers before the tracker changed.
All four new path traces differed on the old adapter. Adding "a/b" then
"a\0\x05b" lost the second key. With "a\0\x01" as the second key the
order was reversed.

K now reads two borrowed Unix path byte strings a component at a time.
It distinguishes root, leading dot, parent and normal components, skips
empty and interior dot components and compares normal names by length-aware
byte comparison. Equal keys keep the original spelling and replace only
the expiry. The adapter holds opaque handles in K-selected slots. Discard
unlinks the supplied spelling. Sweep and destroy unlink retained spellings.

The four fixed vectors compare every intermediate list, including the
11-path example. The replay also exercises repeated separators, trailing
dots and non-UTF-8 bytes. The generated comparison checks one million pairs
against Rust Path ordering. It found 416,108 less, 12,602 equal and 571,290
greater. The integration driver checks the trailing-slash discard with a
real file in scratch storage.

### Skipping K · F2 in both reports

The previous harness accepted 19 passing tests because its own injected
return suppressed the completion trace. These results did not establish
dependence on K. The new gate first executes the unmodified suites.
In a second, disposable build it records which calls each test makes.
It skips **every** call of the selected entry and requires an actual Rust
test failure with exit 101, one failed test and evidence of the bypass.
A passing test, crash, timeout, absent call or build error cannot establish
a refusal. The original markup-detector control has no K calls. Its four
inputs also run in the K corpus.

| Earlier every-call survivor | Check in the adapter build |
|---|---|
| clip_apple_target | Exercise both platform choices through the target projection used by open |
| clip_close_writer | Check pending cancellation, subsequent denial and state after actual Drop |
| clip_reserve | Check the returned allocation capacity for a two-byte HTML payload |
| clip_session | Inspect the generated PID prefix and 16 lower-case hex digits |
| clip_text_action | Use the returned operation in the reducer, including ordinary calls |
| clip_transfer | Retain and drain reply and wake slots, including second empty drains |

Two controls reproduce the reviewers' Rust fallbacks. Each calls the
adapter and then substitutes the pinned Rust answer, either CRC-32 or
plain text. With K skipped, these controls must **pass** their tests.
That is an accepted bypass and disqualifies a normal adapter. The same
inputs must fail with the ordinary adapter when K is skipped. The stock
helpers exist only in the disposable instrumented build.

### Numeric saturation and PNG · later F3, A1 and A3

The saturation mutant stopped accumulating digits at U+10FFFF. Appending
another zero must put the accumulated value outside the Unicode range.
The fixed corpus includes &amp;#x10FFFF0; and &amp;#11141110;, a nearby value
and a valid maximum. The generator also includes these suffixes. The PNG
corpus includes malformed chunk names with an invalid fourth byte and
valid CRCs. The shortened loop fails the fixed replay. Both mutations are
in the 50 named faults, each of which failed at least one K test.

I reran M1–M10 and A2, A4–A9 on the full 343-test suite. M7 targets
the new duplicate branch. All ten M edits and A2, A4–A8 failed. The
named tests also refuse A1, A3 and A10, with the count decrement now in
the AVL header. A9 passed all 343 tests. Leading trim already removed
every space at the left edge, so trailing trim has no work left at the
last byte. The [survivor table](mutation-survivors.tsv) labels this extra
manual edit separately from the kmutate sample.

### Growth · later F4, earlier F3

The old search re-encoded every handle and shifted a sorted array on
insertion. The new tracker uses a K AVL tree with parent links, height,
free list and a sweep cursor. Insert and discard visit a logarithmic
number of nodes. Path comparison costs depend on the common prefix.
An ordered listing walks live nodes once. A sweep visits the ordered
sequence and rebalances on removal. Host vectors grow geometrically.
The K tests check balance, links, exact-size and short loans, 64-bit
expiry, two-child deletion and slot reuse. The adapter test bounds height
after 4,096 descending insertions. The same Rust driver compares mixed
updates, sweeps, discards and final destruction over 8,192 steps.

Median release insertion times in milliseconds, five trials per size,
excluding key creation and ordered listing, on a shared macOS host.

| Descending keys | Rust | K adapter |
|---:|---:|---:|
| 1,000 | 0.103 | 0.235 |
| 2,000 | 0.222 | 0.681 |
| 3,000 | 0.805 | 0.767 |
| 6,000 | 2.075 | 2.526 |

The audits measured the previous implementation in seconds at 3,000 keys.
The runs used different drivers and machine loads. The balance checks,
ordered output and matched traces are the gates.

### Vendor freshness · later F5, earlier F4

All five vendored Base files matched snapshot 006 at that checkpoint. The build prints the snapshot matched by each
file and refuses a byte difference from the newest published snapshot.
The private Base test accepts +123 in the general radix reader and
rejects it in strict JSON escapes. Related Door snapshots were refreshed
from the same merge. No vendored implementation was edited locally.

### Environment note from the earlier review

An inherited macOS 27.2 SDK reproduced the linker failure. The launcher
checks whether ld64.lld can read the inherited SDK and tries installed
Command Line Tools SDKs if needed. On this host the probe selected 26.5.
Neither the checkout nor the system SDK selection is modified by the check.

### Earlier verification on Update 5

The earlier full run used compiler 91ed8193 and the pinned
Rust 1.100.1 toolchain. All 316 vectors and 27 private cases passed on
native O3, ASan/UBSan, Pilot and wasm32. Lean approved 644 sites and
kept 400 checks. The [independent sample](oracle/kmutate.tsv) covered
all 17 local files, refused 494 of 502 edits and left eight equivalent
changes with no timeout. Manual A9 is separate from these 502 edits.

All 33 package tests passed on stock Rust, on K and with JNI enabled.
Both registry runs passed 42 and ignored 23. The instrumented run found
a failing test for each of the 47 bypasses. Separately substituting each
stock Rust fallback into the installed adapter failed the audit with
an accepted bypass on the checksum or projected-text test. Both original
Rust test sources and caller-owned dependencies stayed unchanged.

The [coverage inventory](coverage.csv) claims integrated rung 3.
The coordinator owns independent review. The macOS host exercises JNI
dispatch through the VM request. A live JVM, Swift client and Linux host
were outside this run.
