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
precede eight alternating samples. K was slower on the initial run and
both paths requested 7,296,000 bytes in 4,000 calls per sample. No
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
The second exhaustive sweep uses unoptimized Lean Wasm to shorten
turnaround. The 22 explicit source changes still use release Lean Wasm.

The [second sweep](oracle/faults.tsv) tried all 703 mutations. It
refused 679 with zero timeouts. The [24 survivors](mutation-survivors.tsv)
have individual equivalence arguments. Several remove checks whose
failure still prevents any publication. Others change boundaries
that a preceding check or a nonempty prefix makes unreachable.
These arguments depend on the caller discarding the entire draft
after any negative return.

## Verification

On both native64 and wasm32 the sanitizer has 122 approved and 43
residual Lean sites. The release graph with dependencies has 494
approved and 280 residual sites per target. The remaining checks
stay in the executable. Running the K checks without a Rust source
path gave 24 passing tests in optimized native, forced ASan/UBSan
and Pilot. The 21 batches cover all 1,675 vectors. Three direct K
tests exercise malformed loans and refusal boundaries. Pilot exhausted
no fuel. The same bytes and private tests also passed in Wasm.

Writable loans need `dst.as_mut_slice().take_mut(n)`. Using `take(n)`
instead drops writability and led to LSR0105. The extra method name
makes the borrow explicit. Shared record imports and fixed byte tables
worked without modifying the compiler or web declarations.

## Package controls

I ran the checks in stages to separate Cargo workspaces on the shared
host. The full package run used revision 545d0954d. Its script scanner
still had two redundant width guards. [Evidence](evidence.json) identifies
the owner hash for that run separately. It recorded 2,027,481 calls
from web. The package passed 1,034 tests including its doctest, failed
50 and ignored 250. [The failure log](oracle/failures/exact-static-web.txt)
includes the original unit tests, byte ceilings, missing fixtures and
browser and server diagnostics. No failure is treated as a pass.

The first exact-session-web run recorded 12,236 calls, six passes,
74 failures and one ignored test. The Linux offline runner prevents
binding an Internet socket, including loopback. Some session cases
failed earlier at Unix socket setup. The temporary directory plus
the session digest, process ID and timestamp exceeded the Unix socket
path limit. The harness now places the temporary files directly under
the Cargo target for this package. The initial diagnostics stay in
[the original log](oracle/failures/exact-session-web.txt).

For each failed target I restored the pinned checkout and ran the
original failures with the same options. The [web controls](oracle/failures/stock-exact-static-web.txt)
failed all 50 cases and the [session controls](oracle/failures/stock-exact-session-web.txt)
failed all 74. The sets of names and the file, line and column of
each panic matched the linked runs. This isolates existing failures
in this environment. It gives no evidence about code after a panic
or skipped tests.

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

## Replay after the guard cleanup

I repeated the assigned suites and the full session dependents on
the final K source. Building all 87 web test targets again would
have required another 14 GiB of executables on a shared filesystem
that at times had less free space than that. The package-wide web
numbers above apply only to the initial run. The assigned rerun
matched the 28 previous outcomes with 5,156 calls, all 800 requests
in the stock capture and no new inputs. The 27 passing cases include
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

Each final failure also reproduced at its stock panic location. The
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

The new sweep tried 702 mutations. It rejected 678 and timed out on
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
