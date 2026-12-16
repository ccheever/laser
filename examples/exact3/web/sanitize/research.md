# Web sanitizer experiment

## Inline script baseline

The first byte writer scans validated UTF-8 once after validation. It
recognizes delimiters in the original bytes so replacements cannot turn
into new matches. The K helper checks remaining capacity before each
escape. The caller drops a failed draft and retries. Rust implements
the same output with a growable String and copies untouched runs.

[Raw pairs](baseline.txt) time 2,000 calls including allocation, validation
on the K boundary, conversion to String and drop. The benchmark compiles
the original function verbatim with rustc -O and the K adapter with the
same flags over a Lean release library. A counting system allocator sums
requested sizes including the new size on realloc. This measures allocation
traffic, excluding stack and allocator metadata. Two alternating warmups
precede eight alternating samples. Median times in the new run were 6.47 ms for Rust
and 33.61 ms for K. Both paths requested 7,296,000 bytes in 4,000 calls per sample. No
shipping performance conclusion follows from a single string on a shared
machine. The K path repeats validation and byte scanning on capacity retry.

## Whole module

Base snapshot 006 supplies scalar decoding, validation, Unicode whitespace
and controls, ASCII case comparison, search and decimal formatting.
The URL imports are unchanged copies of contract/types/shared.lsrk and
contract/types/lead/url.lsrk. Sibling imports of WebDynamicSanitizeRefusal
and the contract records worked on both targets. No standalone K port of
the events helper was available. The only required part is one fixed
replace-once operation. `web_wrap_fragment_href` uses two searches for
that anchor, checks uniqueness and preserves the exact Rust error text.

The script and style writers preserve the source bytes of untouched
ranges. SVG and CSS scan for compact tokens while leaving the source
intact for exact local URL matching after Unicode trimming. This avoids
the unbounded temporary compact string of the Rust SVG implementation.
The record-based ownership examples provided the capacity and refusal
pattern. No arena or long-lived object is needed here.

The stock trace covered 808 distinct requests in 26 tests. The publisher
lint and the JavaScript style trace have no sanitizer calls. Replaying
the requests directly keeps Rust in charge of all adjacent publications
and of the test code. Full integration and mutation results follow.

## Adapter and negative controls

The adapter packs slices, translates status and returns owned Rust
strings. It reads the four constants from the built K library once.
The two URL enum types come from contract-types to preserve Rust type
identity. The Rust publisher still owns its inputs and calls. The
test-only observation hook appends a row for each call and carries no
policy. The package forbids unsafe code, so bindings live in a separate
rlib. The source lint in sanitize_tests.rs continues to scan Rust
publishers and its own negative fixtures. It has no call to the runtime
sanitizer.

The first standalone rustc link overlapped a build of a second workspace
using the same target directory. The exact-core rlib became unavailable
during the link. Rebuilding the original library and linking serially
fixed it. Cargo JSON supplies all native dependency paths. The package
test copy and the control copy now use that target sequentially.

Tests pack vectors into batches to keep the K test graph small. The
expected status, expected length and every byte come from the Rust
oracle. Rows with output also run one byte short. Extra K tests cover
invalid UTF-8, invalid tags and every short size of representative
writers. The Wasm runner checks the immutable row bytes after calls.
The mutation driver restricts compilation to dependencies reached by
the sanitizer and differential replay. Its unoptimized Wasm build
still requests Lean. The main builds retain all vendored declarations.

## Assigned suites

The unmodified tests made 5,156 calls through the adapter across 26 of
28 cases. The unit suite passed 5 of 5 with 262 calls in four tests.
The regressions made 3,437 calls in 15 passing cases. A separate
style trace evaluates host-dev.js in Bun without first selecting one
of its template branches. It fails at the same line in the reference.
The web P1 suite made 1,457 calls in seven passing tests. That is the
only test file for which every case exercised K. Each of the 800
distinct adapter requests occurs in the 808 stock requests. The eight
extra stock rows come from nested Rust calls to CSS, scheme patterns,
ID rendering and fragment wrapping. K handles those inside its own
module graph. They are also compared separately in the replay.

## Mutation follow-up

The initial exhaustive release Wasm sweep refused 678 of 713 edits.
Of the 35 survivors, five could hide a regex capacity error on a
long custom scheme. Two changed the refusal for an undersized prefix
before the route hook. A new private test covers both. Four edits
affected two redundant UTF-8 length guards. A validated leading E2
already implies two continuation bytes. Removing those guards avoids
the addition mutation that can overflow on very large strings.
The later exhaustive sweeps used unoptimized Lean Wasm to shorten
turnaround. The 23 targeted faults use release Lean Wasm.

The second sweep tried all 703 mutations. It
refused 679 with zero timeouts. The [24 survivors](mutation-survivors.tsv)
have individual equivalence arguments. Several remove checks whose
failure still prevents any publication. Others change boundaries
that a preceding check or a nonempty prefix makes unreachable.
These arguments depend on the caller discarding the entire draft
after any negative return.

## Verification

The owner has 122 approved and 42 residual Lean sites per target.
The native residuals cover 20 overflow checks, 10 bounds checks and
12 slice operations. Of these, 34 lack a certificate and eight are
classified as nonlinear or wrapping. The removed dynamic comparison
leaves one fewer residual than the prior build. The runtime checks
remain enabled.

Running without a Rust source path gave 25 passing tests in optimized
native, forced ASan/UBSan and Pilot. The 21 batches cover all 1,685
vectors. Four direct K tests exercise malformed loans, refusal
boundaries and rejection of incorrect output. Pilot exhausted no
fuel. The same bytes and private tests also passed in Wasm.

Writable loans need `dst.as_mut_slice().take_mut(n)`. Using `take(n)`
instead drops writability and led to LSR0105. The extra method name
makes the borrow explicit. Shared record imports and fixed byte tables
worked without modifying the compiler or web declarations.

## Full package run

The [current evidence](evidence.json) comes from one invocation of
`./check.sh`. Cargo ran all 87 web test targets and the doctest, plus
both session packages. The Linux runner denies Internet sockets,
including loopback. Several upstream browser fixtures require them.
The web witness in the verifier exercised both K escapers. The full
run recorded all the same calls and outcomes in the three assigned
suites as the earlier scoped run.

| Package | Passed | Failed | Ignored | Sanitizer calls |
|---|---:|---:|---:|---:|
| [Web](oracle/failures/exact-static-web.txt) | 1,034 | 50 | 250 | 2,026,203 |
| [Session verify](oracle/failures/exact-session-verify.txt) | 114 | 6 | 16 | 8 |
| [Session web](oracle/failures/exact-session-web.txt) | 7 | 73 | 1 | 15,814 |

The [web controls](oracle/failures/stock-exact-static-web.txt),
[verifier controls](oracle/failures/stock-exact-session-verify.txt)
and [session web controls](oracle/failures/stock-exact-session-web.txt)
reproduced all 129 failures by name and panic location. That comparison
does not exercise code after the first panic or establish behavior
for ignored cases. The check retained exit 101 for each Cargo package
and exited 1 overall.

## Generated native comparison

A fresh Cargo target isolated the baseline rlib from the package
build. The native driver used xorshift seed `0x119112101184`. Each
of 16 parameterized operations matched Rust on one million valid
UTF-8 requests. Samples include repeated values. The driver also
compared the two fixed JavaScript writers and all four constants.
Each of 15,625 batches checked 13 malformed UTF-8 loans for −2.
A second binary returned early from one selected adapter function.
The intact binary passed and all 18 bypasses produced an assertion
mismatch in 256 iterations or fewer. These checks complement the
three-arm replay. Only native runs the million-iteration stream.

## Earlier experiments with IPC paths

The first session web run passed six tests and failed 74. Some
session cases stopped at Unix socket setup. The temporary directory
plus the broker digest, process ID and timestamp exceeded the local
socket path limit. I ran the assigned suites and the two dependents
again while shortening temporary paths. These earlier runs predate
the final tag lookup change. The 27 passing assigned cases include
the publisher source lint, so only 26 exercised the adapter.

| Package | Passed | Failed | Ignored | Sanitizer calls |
|---|---:|---:|---:|---:|
| [Assigned web tests](oracle/failures/assigned-exact-static-web.txt) | 27 | 1 | 0 | 5,156 |
| [Session web](oracle/failures/assigned-exact-session-web.txt) | 7 | 73 | 1 | 15,814 |
| [Session verify, initial path](oracle/failures/assigned-exact-session-verify.txt) | 81 | 39 | 16 | 0 |
| [Session verify, shorter path](oracle/failures/assigned-short-exact-session-verify.txt) | 114 | 6 | 16 | 8 |

The session packages now both use the shorter path from the outset.
The table keeps both verifier invocations to show the effect of IPC
setup. The web witness test in s4_protocol_validate_scene.rs passed
on the shorter path. It called the K script escaper five times and
the style escaper three times. The six remaining verifier failures
include two CLI scenarios, an unlisted engine static, a retired
Contract operator and two notes fixture expectations. Session web
still requires local servers for its browser tests. No test fixture,
budget or assertion was changed.

Each scoped failure also reproduced at its stock panic location. The
[assigned control](oracle/failures/stock-assigned-exact-static-web.txt)
failed once, [session web](oracle/failures/stock-assigned-exact-session-web.txt)
failed 73 times and the verifier failed [39 times with the long path](oracle/failures/stock-assigned-exact-session-verify.txt)
and [six with the short path](oracle/failures/stock-assigned-short-exact-session-verify.txt).
These are separate runs of overlapping tests. All package failures
remain visible and the assigned integration command exits nonzero.
Rung 3 remains blocked. Only the sanitizer source and the seven-case
P1 suite qualify for rung 2.

## Compiler update 4 audit

The integration branch accepted the existing signatures and refusal
codes. The implementation uses one shared web record declaration and
unchanged contract URL and base snapshot 006 files. None of the four
Rust paths appears in another coverage table. There is no partial
implementation row.

I checked the production source, replay and dependency graph for the
silent compiler issues. There were no duplicate declarations, unresolved
calls, f32 expressions, signed 64-bit slices, arenas or oversized stack
frames in the owner. Its only local arrays hold one u32 each. Two
variable needles deserved independent checks even after the compiler
fix. Ordered SVG and MathML lookup now uses base_compare. Replay
checks bytes in a separate loop after verifying the returned status.
The remaining literal comparisons fit by length tests or prior scalar
validation. A negative replay control changes one expected byte without
changing length. Ten new Rust rows exercise equal-length misspellings
of tags and an attribute. All previous rows remain.

The [current sweep](oracle/faults.tsv) tried 702 mutations. It rejected 678 and timed out on
none. The same 24 equivalence arguments apply. All five edits at the
new lookup comparison and the targeted length-only replacement were
rejected. The Rust driver checks the two Unicode classifications
against the pinned char methods across every Unicode scalar. The
adapter has no serde derives. No operation uses floating-point math.

The [stock](repro/stock.txt) and [linked](repro/linked.txt) trace
diagnostics identify the same two missing callers. This diagnostic
fails by design whenever any original case makes no sanitizer call.
It measures reachability independently from the vector replay and
does not count toward runnable K tests.

## Audit response: text past the u32 slice length

[observed] The audit found the adapter panicked on a 2^32+1-byte tag
and CSS value where Rust refuses (F1), and that the check accepted an
adapter returning Rust's answer (F2). Both reproduced before any change
(commit `8630b4830`). AUDIT-RESPONSE.md has each finding and its check.

What changed in K. Four functions read text in parts with a caller-lent
state, and five take a head plus a `u64` length. The one-shot exports
call them, so the old ABI stays and the vectors cover the shared code.
The SVG value scan changed algorithm. Before, it compared each token
in place from each start byte. Now a ring holds the last eleven
compacted bytes, and K compares it when a byte that ends a token
arrives. The ring is what lets a token span parts separated by any
number of spaces. A local reference is at most 70 bytes, so the state
keeps the first 70 bytes after the first non-whitespace scalar, not a
copy of the trimmed value.

What the checks found. The 1M differential with parts of 32 to 64
bytes found one defect in the new code: the hook writer held back the
last 18 bytes of a part at a byte offset that could fall inside a
scalar. The next part then failed validation (-2). The K vectors for
the hook are ASCII and missed it. Moving the cut back to the scalar's
lead byte fixed it, and a K case with a two- and a four-byte scalar
across that offset fails without the fix. [inferred] Fixed vectors
alone would not have found it. R11's generated inputs did.

What the poison check proves and does not. Each generated binding
call returns an error while a flag is set, and every adapter entry
must then panic. That refuses an entry that never calls K (37 seeds).
An entry that calls K, ignores the error and answers from Rust would
pass. No such entry exists, which I confirmed by reading the adapter.

Cost. [observed] The bench (`baseline.txt`, eight alternating samples
of 2,000 script escapes on a host at load about 190) gave medians of
about 6.7 ms for Rust and 37.2 ms for K, against 6.5 and 33.6 before
the parts. Both request 7,296,000 bytes in 4,000 allocations. The
adapter now writes each part straight into one growing buffer. The
2^32+64-byte comparison ran within the 27-minute native check, at a
peak of roughly 20 GB.

Open. The contract types K lends a URL and the custom scheme list in
one `u32` slice, so those paths still panic at 2^32 bytes (BLOCKERS.md).
The check records it as `contract_url_panics`.

Verification on compiler 335a4d45 (update 6), from evidence.json.

- **Lean.** Approvals rose to 158 of 227 sites in this file, from 122
  of 164 before the change.
- **Mutation sweep.** 924 of 965 faults were refused. The first sweep
  of the new code left 58 survivors. Those that were not equivalent
  led to `test_web_sanitize_part_edges` and to two simplifications;
  the 41 that remain are argued equivalent one by one.
- **An error of mine.** One targeted fault I wrote, `valid>len+1`, was
  itself equivalent, and the check correctly failed on it. I replaced
  it with a fault that drops the `last==1` test.
