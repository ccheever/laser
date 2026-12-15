# Forma edits

## Literal escaping

Rust's Contract literal test provides five strings. The oracle extracts the
unchanged function and those inputs from the binary module. Five further
vectors cover boundary scalars, empty input and non-ASCII text. Every vector
checks exact fit and one byte short. K borrows base snapshot 006's UTF-8
decoder, emits control escapes and quotes and returns a publication length.
There is no heap allocation within the writer. The caller owns backing.
A tab-to-newline mutation must produce a failing replay.

## Operations

The input boundary is the Rust function's decoded Value. A generic transport
retains type, order, byte length and payload. K validates its shape and UTF-8,
chooses all eleven op variants, selects file defaults, builds nested conditions
and reports the first invalid field in evaluation order. The reader lifts tags
and strings into Rust enum storage. The capture wrapper calls the original
function on the original Value first. It serializes that result independently
of the adapter. The first run observed 340 calls including additional probes
and 64 distinct input and result pairs. A tag swap failed the three-arm replay.

The assigned integration binaries include direct lowering and compile calls.
Running all 82 against the adapted CLI does not mean every case used a port.
An external dependent imports only the library. Keep partial claims separate
from package-wide replacement.

The literal microbenchmark allocates and drops both results on each call.
See oracle/baseline.txt. The K caller reserved six bytes per input byte plus
quotes. The Rust string grew as needed. Clock noise, the reserve policy and
the small distribution prevent a replacement conclusion.

## Rows, lines and parameters

The edit and history scanners can share quote and comment handling but differ
on an unmatched close. The inverse records the count as well as the byte
range of inserted lines. An empty range can stand for either no lines or
one empty line. The Rust sweep checks all three cases of prefix, suffix
and empty overlap and includes invalid spans. Rust owns syntax parsing and
lends component and parameter names and line numbers to the parameter editor.
The first expanded replay passed 160 cases across three builds, with 31
parameter probes, 54 scan, undo and span probes, and the 75 prior cases.

## Splitting and history

The split replay exercises missing and null fields separately, checks positive
u32 locations, strips one state colon, and retains the position of design ops.
The history join compares first values, scans the first occurrence of each
block and checks border order among common keys. Numeric zero signs compare
equal. Rust still projects the literals, scans styles and renders JSON. A
separate wasm32 build ran all 198 replay cases through Node. Eleven seeded
mutants were rejected.

## Final differential coverage

The committed replay contains 331 Rust vectors. The ten literal vectors
check every shorter capacity. There are 64 distinct design operation
records from 340 calls including probes, 54 line, history and span
records, 31 parameter records, 28 split records, 15 history comparisons,
14 row and placement cases, 32 state edits, 33 request cases, 26 file
selections and 24 comment checks. Eight further K tests cover misuse and
internal capacity boundaries. All 339 cases passed on optimized native,
ASan/UBSan, Pilot and freestanding wasm32 in Node. Lean approved 995 of
1,546 production sites and 3,863 of 4,498 sites in the standalone Wasm
test build. Residual checks remain active.

The native line sweep uses seed 0x7949d05e for a million pairs and span
queries. It compares inverse payloads, restored bytes, one-hunk unified
diffs, quote and comment handling, word validation, overlap and selected
value ranges. The design-op sweep uses seed 0x684cdcf7 for another
million lists with missing or mistyped fields, nested conditions, and
multiple operations. It produced 319,498 successes and 680,502 errors.
The original Rust bodies and Cargo's actual exact-forma and serde_json
artifacts supply the expected tags, text, list order and first errors.
These generated comparisons run natively. The smaller committed sample
is what the other builds replay.

## Mutation findings

The targeted faults and sampled mutations use different commands.
The twenty hand-selected edits must each produce a failed Laser test.
The audit samples four small changes per file with kmutate seed 1.
The 60 final samples were refused. The machine-readable list includes
the changed source text. Sampling leaves untested branches possible.

Several first attempts survived. The high-value misses were a stale
digest of the right length, signed zero compared with a nonzero number,
a non-border row moved through the middle of a border group, removal of
a row sharing its line and forgetting a header across a comment. These
now have probes. Invalid UTF-8, malformed loans, partial decimal writes
and short payloads have separate checks. A pair of integer boundaries
was moved to private checked helpers so a test can distinguish the last
legal length from the first unrepresentable one without allocating 4 GiB.

## Dependencies and friction

The syntax state vocabulary comes from contract/syntax/tree/state.lsrk.
Only the required helpers are joined from the unchanged copies. Base 006
supplies UTF-8, whitespace and SHA-256. Serialized Value traversal, field
ordering, path sorting, last-value replacement, line navigation, escaping
and decimal emission are local K code. cli_fe_unknown implements Forma's
bounded_words rule for the two pieces of the unknown-operation message.
It truncates at a scalar boundary before allocating a full diagnostic.
The generic Forma folding implementation expects a contiguous input and a
larger joined provider set. No complete parser, formatter or folded app
is reproduced here.

The macOS 27 TAPI stubs failed with ld64.lld on this machine. The harness
selects the installed 26 SDK for Laser tests unless SDKROOT is supplied.
One parameter editor failed Lean's cutpoint check with a counted loop and
nested padding loops. A while loop and a checked space writer passed.
An attempted mutable local slice failed LSR1013. A helper now receives
the immutable declaration kind. These changes preserved the checks.

## Timing and memory

In oracle/baseline.txt each of the nine pairs covers 80,000 literal calls.
Median elapsed time was 7,065,708 ns for Rust and 4,216,917 ns for K.
The largest Rust result capacity was 32 bytes. The K caller reserved
80 bytes for the largest input. The paired process reached 2,457,600
bytes of resident memory on a separate run. This measurement cannot
attribute resident pages to one implementation. The reserve policy is a
space regression on this workload. These shared-machine timings do not
estimate server throughput.

## Limits on integration evidence

The assigned tests remain partial. Some cases drive the binary and
others call compiler or lowering entry points directly. Only observed
operation requests are harvested automatically. Other interfaces have
purpose-built probes. The adapter calls K at run time, but still relies
on Rust for syntax, app-level effects, diagnostics and aggregate output.
The K functions accept private argument projections, without a shared
store root or a session effect log. The dependent exact-agent-mcp only
links the contract library. Its passing tests cannot demonstrate coverage
of the binary-private functions. See REPORT.md and evidence.json for the
stock and adapted package failures.
