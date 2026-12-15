# Response to the independent js/admit audit

The audit covered 471fed02. This response accompanies the new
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

[observed] The current provisioned pin is dc92ac9b. The old af0e038d
pin in the guide predates that rollout. The compiler labels the ABI
with git unknown. [The gate](oracle/evidence.py) checks the SHA-256
of both executables against known builds of the current pin and records
the actual hashes. It also checks each source and test digest. Supplying
an incorrect K_PIN, LASER_SHA256 or LASER_LEAN_CHECK_SHA256 failed
in three separate trials. Independent builds require a trusted digest
for each different binary. Both targets verified and reported 588 of
895 sites approved, with 307 residual. The gate rejects a drop below
588 approvals or an increase beyond 307 residual checks.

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
