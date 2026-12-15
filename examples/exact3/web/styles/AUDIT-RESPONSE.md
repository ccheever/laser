# Web styles audit response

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

`oracle/audit.py` reproduces the twelve review edits and four direct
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
matches snapshot 006 byte for byte.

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

## Clean checkout replay

A Git export of the committed group, shared declarations and vendored
dependency sources passed `./check.sh wasm` on Linux with RUST_TREE,
EXACT3_BASE, LASER_CACHE_DIR and CARGO_TARGET_DIR unset. It ran 178
tests, 4,170 direct ABI calls and 16 negative checks. The production
Wasm build contains no test exports. The test module is built separately.

## Differential results

The final production join has 455 distinct declarations, five dynamic
needle sites and a largest fixed array of 800 elements. Lean approved
1,102 sites and retained 661 dynamic checks on each target. All 178
tests passed under native O3, ASan/UBSan, Pilot and freestanding Wasm.
The run reproduced 5,045 fixed records in 13 files and detected every
one of 22 adapter skips, seven native edits and 16 Wasm edits.

| Generated input | Compared | Different |
|---|---:|---:|
| HTML and CSS escaping | 3,000,000 | 0 |
| Length tokens and publication | 2,200,000 | 0 |
| Option code and restoration | 1,000,000 | 0 |
| Keyframe binding and output | 1,000,000 | 0 |

The refusal totals and additional invalid-byte probes are in
`evidence.json`. All 40 edits sampled in the repaired reader and all
40 sampled in the option proof failed their replay.

Across eleven group-owned production files, `kmutate` tried 439
edits with seed 1055. Of these, 431 failed and eight produced the
same result. The surviving edits match the eight explanations in
`mutation-survivors.tsv`. None timed out. The per-file logs are in
`oracle/mutations`. This is a sample of the possible edits.

The three source files hold rung 2. The six test files hold rung 1.
The linked style tests passed eight of eight. Both failing scoped
publication maps and all six failing routes names match stock Rust.
Rung 3 requires the original integrated suites to pass.

## Integrated result on compiler update 6

The final `STYLE_MUTATION_JOBS=1 ./check.sh` returned 1. The first
pass over all 88 web targets recorded 1,018 passes, 66 failures and
250 ignored tests. During a shared-volume outage, 16 control_slice
tests failed creating temporary directories or publication files.
The entire target passed 24 of 24 on rerun. Counting the complete
rerun in place of its first result gives 1,034 passes, 50 failures
and 250 ignored tests. The dependent passed 85, failed six and ignored
21. Both sets of failure names then matched stock, including nested
reports. The raw run is in `evidence.json` under `rung3`, with the rerun
command, log and adjusted counts under `rung3.resolved_control`.

The lead's newer join exposed nine private motion declarations with
different callees in styles and edits. The complete private closure now
uses styles names. The original copies are unchanged. The lead build
including styles and 39 other groups passed native and Wasm verification,
exported all 40 styles functions and passed 189 embed calls. NOTES.md
gives the reproduction. The lead owns the hold list.
