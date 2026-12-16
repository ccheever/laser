# Web styles audit response

## Second review of the nine confirmed rows

The second review found no wrong result. The three source rows remain
complete at rung 2 and the six test rows remain replayed at rung 1.

### G1. Discarding an answer from K

The previous 22 early-return probes could miss a call to K followed by
a return of the stock Rust answer. The scratch adapter now changes the
low bit and the top bit of the result word independently for three
inputs. The caller must observe each change, including for a zero mask.
In a separate Cargo run the harness applies the auditor's exact edit to
the scratch adapter, keeps the K call and returns the Rust value. It
requires the named test to fail at the mask assertion and restores the
adapter. A build error cannot satisfy this check. A thread-local guard
also detects fallback into the 18 runtime Rust bodies during normal
comparisons. The two constant lookups and two iterator probes retain
their ordinary result and early-return checks.

### G2. Mutation sample and linked tests

The digest in `oracle/mutations/index.json` covers the joined K module
and tests, the Wasm comparison driver and its escape vectors. The check
validates each source and log digest and the precise set of documented
survivors. The nine unchanged samples retain their commands and compiler
pin 335a4d45. On 3214567e the length reader and keyframes each rejected
40 of 40 edits with no timeout. The combined sample rejected 433 of
439 edits. Six equivalent edits are explained in `mutation-survivors.tsv`.

### G3. Keyframe membership

The earlier two linear searches could each cost quadratic time. K now
heap-sorts the borrowed name spans in place, compacts equal neighbors
and searches by byte order. The upper bound for n occurrences and r
rules is O(n log n + r log n) name comparisons. Rule order and duplicate
rules survive. Tests exercise empty and singleton sets, odd and even heap
sizes, repeated keys, common prefixes, enclosing conditions, short
parser scratch and dynamic fallback. The linked scale test compares
whole stylesheets to the original Rust BTreeSet implementation for five
sizes from 512 to 8,192 bindings with unused and duplicate rules.

### Other seeded edits

The original Wasm replay accepted `dot_digit`. The native generated
comparison already detected it. I reproduced the Wasm gap and observed
the new `test_web_styles_fraction_boundary` fail with that same edit.
It checks the cursor at a final dot, before a unit and before a digit,
and compares the flags for `5.%`, `5.1%`, `5.cqw` and `5.1cqw`.
I removed the redundant `var_cdo` branch. A less-than sign cannot
start a name. The CDO token still consumes all four bytes and the
reader distinguishes `var(<!--)` from a declared local inset. The
targeted replay includes the nine non-equivalent edits in this review.
The vendored text file also matches base snapshot 007 byte for byte.

## First review and repairs

The review of `513a16a27` refuted the length reader. I added the
reported inputs to the stock Rust observer before changing K. The
old reader disagreed on 19 of the first 174 fixed lengths. Four
batches failed on each native test arm and Pilot. The first failing
vectors and the new generator are in `83645ab39`.

## Findings and checks

| Finding | Change | Regression check |
|---|---|---|
| F0, native link on macOS | The review machine's linker rejected the SDK's `arm64e.x1` stub, even for an isolated program. Added `./check.sh wasm` and moved Wasm replay and the targeted audit edits ahead of native tests. | The Wasm command needs no Rust tree or native test linker. The regular check still requires native O3, ASan/UBSan and Pilot. The Darwin linker remains unverified here. |
| F1, hash names | A hash can start with a digit or a single hyphen as well as an identifier. At-keywords still require an identifier. | `#-5%`, `#-5cqw`, exponent and inset combinations, `#-.5%` and `@-5cqw` compare both read flags and output. The `hashdash` edit must fail. |
| F2, CDO | Consume `<!--` as one token before interpreting a following number, URL or variable. | `<!--5%`, `<!--5cqw`, the reported escaped-newline URL refusal, incomplete delimiters and local inset reads distinguish `cdo`. |
| F3, CDC | Recognize `-->` at the start of a token. It cannot satisfy a pending variable name. | The exact diagnostics of `var(-->)`, `var( -->)` and `var(--)` distinguish `cdc`. |
| F4, string escapes | Quoted strings and URL escapes now consume up to six hex digits and one optional whitespace character. CRLF counts as one. | The embedded-NUL example, LF, CR, FF, CRLF, a seventh digit and a second whitespace exercise block closure and masked reads. The `stringhex` and `urlhex` edits must fail. |
| F5, Return | The original proof already terminates control flow at Return. Added two positive payloads and an adjacent target control to the stock vectors and varied the proof in the generated stream. | The jump to byte 13 skips None and Return. Rust and K recover red or blue at the last Return. Removing the Return guard makes the `retfall` test fail. |
| F6, Unicode ceiling | Added exact unmapped-name messages for U+10FFFE, U+10FFFF, an escape above the ceiling, zero and both sides of the surrogate range. | The `cpmax` mutation replaces the highest scalar with the replacement character and fails the byte comparison. |

The reviewer supplied examples and a grammar description. The original
random stream was unavailable here. The new `oracle/generate.rs` stream
uses a separate seed and 1,200,000 compositions in addition to the
original million lengths. Before the fixes, the combined stream gave
111,334 differences. The first four fixes left 60. These exposed two
more cases. An escaped NUL in a name must decode to U+FFFD. In an
unquoted URL the first unexpected byte after whitespace is consumed
before bad-URL recovery. Only an escaped closing parenthesis or backslash
is special during recovery. Four failing records were saved before
the second repair. The same 2,200,000 lengths then matched, including
the raw alias mask, percent and container flags, acceptance and every
byte of the published text or error. This is a separate comparison
from the reviewer's 86,266 differences.

## Scope of the evidence

`oracle/audit.py` includes the twelve first-review edits and four direct
regressions of F1–F4. Each must reach a Wasm assertion failure. Build
errors and timeouts cannot pass this check. The separate per-file
`kmutate` campaign uses the committed vectors. Its first sample of
the repaired scanner exposed four more gaps. The additional vectors
exercise escaped delimiters in bad URLs, comment termination and
dimensions in the first position of a variable call. A further control
uses `var(-->a)` from the generated Rust stream to ensure a later
identifier cannot supply the missing name.

The check counts actual Wasm ABI calls separately from the exported
tests. It verifies the full set of stock observer names and records
the Lean approval and residual counts. The dynamic-needle comparisons
include equal-length decoys and a nonzero offset. The only caller of
the vendored number printer in this group selects mode 0 or mode 1
in `web_styles_number`. The mode 6 threshold discussed in the review
cannot be reached through this interface. The vendored base text module
matches both snapshots 006 and 007 byte for byte.

The reviewed ownership boundary remains in place. The Rust host
lends typed inputs and calls plan, kernel CSS, mode, lowering, height
drag and asset services. K owns the reader, projection decisions,
keyframe writer and option proof. The two inherited-dial tests still
call Contract directly. Their plan predicates run separately in K.


On a second adapter read I found one decimal conversion in the missing
font-stack error. The host now supplies the original unsigned handle.
K owns the digits and the diagnostic. Direct checks cover zero, 65535,
exact capacity and a one-byte shortage. The stock observer also compares
the adapter against Rust for handles 0, 1, 123 and 65535.

## Verification on update 7

The default run used compiler 3214567e49a7c269f30b969994aa3e2fde1541a2.
The production group has 458 distinct declarations, four dynamic
needle sites and a largest fixed array of 800 elements. Lean approved
1,124 sites and retained 676 dynamic checks on each target. All 185
tests passed under native O3, ASan/UBSan, Pilot and freestanding Wasm.
The run reproduced 5,045 fixed records in 13 files and detected every
one of 22 adapter skips, the discarded K result, seven native edits
and 25 Wasm edits. A separate rerun checked version 2 reports, the
entry path, completion status and each individual test name. Its
replay and mutation results matched the default run.

A Git export of the committed group, shared declarations and vendored
dependency sources passed `./check.sh wasm` on Linux with RUST_TREE,
EXACT3_BASE, LASER_CACHE_DIR and CARGO_TARGET_DIR unset. It ran 185
tests, 4,170 direct ABI calls and 25 negative checks. The production
Wasm build contains no test exports. The test module is built separately.

| Generated input | Compared | Different |
|---|---:|---:|
| HTML and CSS escaping | 3,000,000 | 0 |
| Length tokens and publication | 2,200,000 | 0 |
| Option code and restoration | 1,000,000 | 0 |
| Keyframe binding and output | 1,000,000 | 0 |

The refusal totals and additional invalid-byte probes are in
`evidence.json`. All 40 edits sampled in the repaired reader and all
40 sampled in the option proof failed their replay.

## Linked results for G2

The default `./check.sh` returned 1 after the complete integration.
The linked copy kept all six assigned test files byte-identical.
The eight style tests passed with ignored cases enabled. The browser
fixture matched all 1,166 stock cases. Dimensions passed 18 and failed
two with both observed publication maps identical to the stock failures.
The two inherited-dial and three value-projection tests passed.

| Suite | Passed | Failed | Ignored |
|---|---:|---:|---:|
| exact-static-web, 88 targets | 1,034 | 50 | 250 |
| exact-web-routes-check | 85 | 6 | 21 |

All 24 control_slice tests passed on this run. No retry or count
adjustment was needed. Each failure-name set, including nested reports,
equals its stock counterpart in ../oracle/failures/stock-*.txt.
The counts use the final summary per target. The remaining failures
include publication and script baselines, missing esbuild and blocked
sockets. Rung 3 requires the unmodified suites to pass.

The separate ten-group join including styles and edits passed both
targets and 189 embed calls. In the 39-group assembly the native
verifier reports an unresolved images import from nodes. NOTES.md
gives the diagnostic, reproduction and comparison without styles.
