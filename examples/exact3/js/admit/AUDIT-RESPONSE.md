# Response to the independent js/admit audit

The first audit covered 471fed02. [Round 2](#round-2) covers the
follow-up at ff3c572c and supersedes the earlier check and timing details.
This response accompanies the new
[evidence](evidence.json) and [coverage](coverage.csv). All claims stop
at rung 3. Only the coordinator can award rung 4.

## F1. Input length and allocation

[observed] Commit 522e8074 added [the native vector](oracle/large.rs)
before the fix. The original run failed at large.rs:37.

~~~text
assertion 'left == right' failed: 238609293 bytes ending ""
  left: 1
 right: 28
~~~

The length test had reserved two token rows per byte regardless of
content. [K](lex.lsrk) now checks the actual row demand for the next
token, template pair or EOF padding. [The entry point](lib.lsrk) checks
the initial scratch loan. [The adapter](oracle/adapter/lib.rs) grows
token or output storage on status 3 or 4 and reruns from the beginning.

[observed] Native report bytes match Rust at 238,609,292 and 238,609,293
bytes, both all spaces and ending in window. Dense punctuation and
template tests fill the initial loan, exceed it and retry. Separate
[adapter tests](oracle/adapter/large.rs) cover the reported failing size
and growth of both loans. The former source limit is gone. Portable u32
slice and output bounds remain as specified in [the README](README.md#calling-the-library).
These tests do not establish equivalence beyond those bounds.

## F2. Accepted mutations

[observed] The ten changed behaviors below now fail. The first two
UTF-8 edits target the corresponding checks in [base 002](vendor/base/text.lsrk).
The valid sources run against stock Rust, all three K arms and the larger
differential. Direct [K](lex_test.lsrk) and [Wasm](oracle/mutation.js)
calls cover invalid bytes and ABI misuse outside Rust's typed API.

| Audit seed | Refusing example |
|---|---|
| m01 | F5 80 80 90 is invalid UTF-8. F6 and F7 leads also return 2. |
| m02 | For window, 144 token words and five cooked bytes return 3. A separate test shortens only the word loan. |
| m03 | A seven-digit escape in `"\u{0000041}" in globalThis` fails. Its six-digit neighbor succeeds. |
| m05 | U+200D continues an identifier after a. U+200C, U+200E and escaped forms are also covered. |
| m07 | A bare or quoted `\u{41` at EOF gives the exact Rust error and span. |
| m09 | C2 06 returns 2. Additional malformed second, third and fourth bytes are covered. |
| m10 | Vertical tab and form feed between typeof and window produce distinct reports. |
| m12 | `for (;x of [k];) {}` resets the loop's left-hand state. |
| m15 | Destination sizes 0 through 27 return 4. At 28 the empty report fits and window still returns 4. |
| m16 | Grants 8 and 0xffffffff return 1. All valid masks run on both origins. |

[observed] [The seed list](oracle/mutations.py) also retains m04, m08,
m11 and m13 as negative controls alongside the original 55 edits.
[inferred] Two audit edits have no distinguishing output. For m06,
at most six hex digits accumulate to 0xffffff, below u32 overflow.
For m14, a following close parenthesis at depth zero breaks either
immediately or on the next iteration. Neither is counted as a refusal.

## F3. Independent checkout

[observed] I exported the tracked crate with git archive and invoked
[check.sh](check.sh) by path from outside the export, with fresh build
and compiler cache directories. The K-only run omitted RUST_TREE.
It built and verified both targets with the committed Unicode table
and vendored text. The full run used the original Exact3 tree. Both
runs omitted the lane and coordinator environment variables.

[prepare.py](oracle/prepare.py) creates a temporary manifest and copies
the pruned lockfile for the two path dependencies. Cargo stays offline
and locked and never resolves the unrelated ibex3 checkout. The full
run compares regenerated Unicode, matrix and replay files byte for
byte with their committed K. Logs, binaries and fresh evidence go to
the configured build directory. The exported crate remained unchanged.

## F4. Tool identity

[observed] The first repair used dc92ac9b. Its executable digest checks
and site-count floor tied the gate to the first host's binaries and
the original 588 approved and 307 residual checks. Round 2 removed
both dependencies. See N2 through N4 for the replacement.

## F5. Count provenance

[observed] The driver parses the Rust test summaries and the three-arm
pass totals. [The harvest](oracle/harvest.sh) separates matrix,
boundary, random and audit packets. [The decoder](oracle/replay.py)
counts complete records in each stream and checks the total and digest.
The first 592 packets still hash to the pre-audit digest. With 21 new
ones there are 613 in 39 groups. [The native harness](oracle/check.rs)
increments the retry counter only after both the short and exact-fit
assertions and the byte comparison pass. Its 212 retries cover both
entry points on the 106 extracted matrix sources.

## F6. Coverage and integration

[observed] The 508-line matrix file is replayed. Its 191 original calls
carry exact answers, and its four unmodified tests pass through the
adapter. Both unchanged exact-js-prelude tests and two adapter-specific
tests pass. The matrix and dependent binaries contain 113 and 111
laser_ja_ symbols respectively, with no Rust admission lexer or analysis
symbols found by nm. K owns the three source files, 2,442 lines.
The adapter supplies storage, marshaling and public data types.

## F7. Mutation coverage

[observed] Each seed builds independently for native64 and Wasm.
[Native](oracle/mutation.rs) and [Wasm](oracle/wasm.js) compare against
the same 62,816 calls verified against Rust, stopping at the first
mismatch per comparison. Each Wasm mutant also faces the raw ABI checks
and harvested packets. The unmutated controls must consume the complete
corpus. Only an explicit mismatch counts. Compiler errors and harness
failures fail the gate. The class-frame edit m04 must fail the native
comparison. Detailed first mismatches are in mutations.json under the
printed run directory.

[observed] Wasm refused all 69 seeds. Native refused 65 during the
full differential, including m04 at zero-based call 20,160. The other
four (m01, m02, m15 and m16) require invalid bytes, inadequate buffers
or invalid grants. The 156 raw Wasm calls exercise those conditions.
The separate predicate mutation also failed its three-arm test.

## Round 2

[observed] The second audit confirmed all four coverage rows and the
first round's ten counterexamples. No source implementation moved into
Rust. The following changes address the remaining findings.

### N1. Behavioral gaps

[observed] [The harvested cases](oracle/cases.py) now include both
sides of the new source boundaries. [Wasm calls](oracle/mutation.js)
and [native loan tests](oracle/large.rs) cover arguments that cannot
be expressed through the Rust interface. [The seed driver](oracle/mutations.py)
includes all the edits below, including both forms of n6.

| Seed | Check |
|---|---|
| n1 | 8,194 exclamation marks followed by two backticks leave one slot for a pair. K must request more rows with status 3. Test neighboring counts and successful growth too. |
| n2 | An escaped digit at the start of an identifier is refused. The same digit is valid after a letter. |
| n3 | Invalid grants or origin win over invalid UTF-8. Invalid UTF-8 wins over insufficient scratch, which wins over a short destination. |
| n4 | An overlong Unicode escape after a template newline reports line 2. A six-digit neighbor after CRLF succeeds. |
| n5 | Test a surrogate pair ending exactly at EOF, one byte short and with a following character. Check both the identifier and the error span of a quote missing its terminator. |
| n6 and n6b | `x.for (a of [k])` and optional chaining preserve the dynamic-key refusal. A real for-of header has different behavior. Include for-await and the semicolon reset. |
| n7 | In a template substitution, braces within the first argument to f must leave the following window reference visible. Include nested objects too. |
| n8 | At 8,193 tokens the initial loan lacks the fourth EOF row. At 8,192 it fits. |

[observed] I ran kmutate with the default seed and sample size on all
14 implementation files, including the vendored text file, against
copies joined by [the sweep script](oracle/sweep.sh). The first pass
used the 613 committed packets and their verified differential while
the new vectors were being assembled. Two data-only files had zero
candidate edits. Of 445 attempts, 372 were refused, 72 survived and
one timed out. The timeout inverted the error branch of base_validate
and stopped making progress on invalid input. A valid UTF-8 control
now runs first and detects that edit without a timeout.

I retried the survivors against the expanded corpus and private guard
tests, trying each possible operator position where the output was
ambiguous. The new tests cover decimal, octal and BigInt guards, UTF-8
and surrogate endpoints, regex flags, token categories, word dispatch,
assignment and destructuring, headers, report capacity, resumptions
and vendored helpers. A repeat sweep of lib, output, records and base
text found 116 refusals and four survivors in 120 attempts with no
timeouts. The new state-length test then refused the non-equivalent
survivor in that group. It checks 23, 24 and 25 words and a completed
continuation on three arms. [The table](mutation-survivors.tsv) gives
the nine remaining equivalences across both passes and the two from
round 1. Repeat trials overlap and are not additional unique seeds.

The seed stage rejected all 78 behavior changes on Wasm and 71 on
the native differential. Four from round 1 and three from round 2
(n1, n3 and n8) needed raw arguments. The class-frame mutation
failed both full comparisons. The new member guard mutations both
failed at vector 624. The old meta and BigInt hangs completed with
mismatches at differential calls 1,600 and 2,816 respectively.

### N2. Portable completion and time limits

[observed] The gate records executable digests without imposing one
host's binaries. Both Node comparators return from the loop on a
mismatch and set process.exitCode instead of forcing process shutdown.
[The stage runner](oracle/limited.py) limits ordinary stages to 900
seconds and the seed batch to 3,600 seconds. Each compilation or link in
that batch has 120 seconds and each comparison has 90 seconds. A timeout
is a check failure, never a mutation refusal. A deliberately stalled
child was terminated and reaped at its test deadline. The benchmark
now uses wait4 and normalizes RSS to bytes on macOS and Linux.
I ran from a clean git archive on macOS arm64 with a fresh Cargo
target and compiler cache, RUST_TREE explicitly set and no digest
overrides. The K-only build omitted RUST_TREE. I could not rerun
on Linux. The scripts use the same K sources on both systems.

### N3. Lean and observable behavior

[observed] Both target builds and verifications still require Lean.
The check records counts and verifies their consistency. It no longer
uses absolute counts as a behavioral test. The dotted header and
semicolon inputs independently reject n6, n6b and m12. The K guard
suite checks source and destination sentinels without allocating
multi-gigabyte buffers. The dedicated predicate refusal is measured
from the failing three-arm control.

### N4. Provenance

[observed] [The evidence writer](oracle/evidence.py) takes the pin from
K_PIN, checks LASER_PIN if supplied and records both tool hashes and
rustc --version. It checks the four Rust file hashes and regenerates
the Unicode table with the selected compiler. The pin is a provisioning
claim. The executable digests identify what actually ran.

### N5. Progress through growth

[observed] [K](lib.lsrk) now owns a 24-word continuation in a fourth
exclusive loan. The adapter holds it across resizes. Token retries keep
the lexer cursor and open stacks. Report retries retain previous findings,
their counts, the context after the current token and its index. Rewrite
retries start at the pending replacement or final gap, preserving finished
bytes. K tracks finished replacements so that repeating a completed
replacement is detectable even if the bytes would agree. The two
original ABI entry points still start fresh.

[observed] Fourteen native resumed calls matched one-shot bytes after
12 token, 50 report, 22 rewrite and four lexical-error retries. Each
harvested Wasm packet also runs one byte short and resumes at exact fit.
The adapter tests now compare the full 238,609,293-space rewrite.
[The benchmark](oracle/bench.rs) verifies report and text digests before
printing pairs for the short case, a 4 MiB module and the sparse input.
See [the measurements](research.md#round-2-measurements) for the raw
times, memory and limits of that comparison.
