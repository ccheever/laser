# Development command experiments

## Terminal guard

The Rust oracle includes the unchanged functions from terminal.rs
with a local std module for deterministic TTY, environment, child and
hook observations. Neither arm changes the real terminal. Every case
checks the arguments, stream inheritance and null streams, plus an
ordered trace of command failures, returns and callback effects.
There are 16 flag combinations, 729 status sequences on the live
pair, three cleanup schedules and six byte strings. The hook runs
both before and after ordinary destruction. The first sweep missed
the incomplete last scalar. A separate truncated sequence kills that
mutation. The first directed rerun referenced a missing vector and
stopped with StopIteration. Adding the vector produced 14 refusals.

[The measurements](oracle/terminal-cost.json) alternate 15 orders of
optimized original Rust, K through the adapter and a repeat of Rust.
Each process does 10,000 simulated guards including trace allocation.
The medians are 1.869, 2.897 and 1.817 µs per guard. The paired median
change for K is +65.0% with a bootstrap interval of -2.4% to +146.5%.
The repeated Rust control gives -16.9% with -35.9% to +79.2%. Peak
RSS is 2,949,120, 3,014,656 and 2,949,120 bytes respectively. No parity
claim. Real stty startup and blocking prompts are outside this cost.

## Sub-RFC for borrowed operation arguments

The command and its arguments currently cross the ABI as a copied
NUL-separated buffer. Can a generated read-only view of a static
list give the host separate byte spans with a proven lifetime?
Measure a version that removes string copying and splitting while
keeping validation of host output, reentrant panic restoration and
the saved-mode lifetime. Compare with direct Rust argument lists
and reject a design requiring a general allocator or an unchecked
pointer. The lane excludes reviewers. All three seats remain open.

The repeat automatic sweep refused all 40 seeded changes with no timeouts.

## Input watch

The 18 sequences in oracle/watch.jsonl encode 247 changes. Each row
contains an observation or callback action, visible file size, hidden
import size, surface size, presence of the strings directory and
the manual flag. Zero size denotes absence. The second array records
the Rust callback count. The comparison uses two isolated real
directories. It also runs the original macOS package closure and
two-target retirement tests without changing their bodies.

K owns the sorted stamp tables, target membership, removal,
directory stack depth, refresh before publication and callback
order. Rust retains the live directory handles, performs each
requested metadata lookup, lends the allocation for the numeric and
byte tables and converts Unix path and time representations. The
provider path comparator and surface file name come from the
unchanged Contract CLI publish source in vendor/contract_surface.
The macOS K provider has no watch_inputs implementation yet. Use
the real Rust provider as the local dependency until that lands.
The current key codec targets Unix paths. The Windows path
representation is still open. The spelling changes below address
metadata probes through trailing directory components. The watch row therefore stays partial.

The first extraction selected the wrong end of the test module
and failed Rust name resolution. A live invalid-byte filename
returned OS error 92 on this Mac. The K suite checks that byte
directly and Unix filesystems that accept the name run the live
case. The initial Wasm build failed the Lean cutpoint check for
xdw_run. Splitting a single observation and the bounded copy from
the outer sequence traversal kept all checks intact.

The [watch cost](oracle/watch-cost.json) uses a 64-file tree, 150
captures per process and a manual callback every tenth capture.
The first snapshot is outside the timer. Original Rust and the
adapter ran the same operations. Median times in µs were 783.97
and 782.79. The paired change was -16.7% [-41.9, +51.0]. The
repeat of Rust measured 792.21 µs and +31.6% [-57.9, +112.1].
Peak RSS in bytes was 3,112,960, 3,276,800 and 3,096,576.
The intervals do not establish parity. The terminal rerun in the
same joined binary also showed a regression of +67.0% [+43.3,
+116.6]. Its earlier measurement remains in terminal-cost.json.

## Sub-RFC for byte spans from a sorted table

An internal accessor returning a subslice of the name arena
failed with LSR1002. The suggested project parameter failed to
parse. The table repeats the checked tail and take expression at
each call. Permit a helper returning a proof-bound span with one
named input lifetime. Check alias rejection when a caller wants
to compact the table during a borrow. Compare the generated bounds
checks and timing of a large sorted insertion with the existing
offset implementation before adopting the change.

## Watch boundary checks

The first pair of sweeps caught 39 store faults and 36 controller
faults out of 40 each. Added cases include unused time payloads
with no modification time, short completions, mismatched requests
and directory stack underflow. The rerun caught 40 and 39 with no
timeouts. The remaining header comparison cannot change the result.
See ../mutation-survivors.tsv. The dev rerun made 1,080 Wasm calls.

## Preview request path

The reference uses private functions from the pinned server. Capture
and replay 17 JSON inputs, 16 path sets and 312 redirect attempts.
The duplicate capture /p/:x/:x with /p/a/b initially gave /q/a
instead of /q/b. The location table keeps the first capture while
Rust overwrites it. xdr_shadow hides previous bindings only within
the private rule before loc_rewrite. The nine source files under
vendor/location are byte-identical to the provider. The scratch
join selects whole declarations, changing only indentation. K uses
base_json to normalize duplicate keys and map ordering before
base_pull and base_unquote read the row fields. The first directed
alias mutation selected an input that both programs rejected. Keep
the positive example and add an independent conflict rejection.

The parser comparison covers 316 streams including interrupted reads,
timeouts, EOF, UTF-8, line and aggregate budgets, authority and header
rules. Compare consumed bytes, reads, clock effects and typed results.
The writer comparison uses 864 schedules and 26 HTML cases. The
integrated driver compares 17 file results and 600 byte streams from
a simulated connection and real temporary files. It varies snapshots,
verbs, authority, directory indexes, status overrides, redirects,
missing files, symlinks and sparse files above the limit. These are
Unix results. Path prefixes on Windows and actual network timing are
unmeasured. Handles, snapshot storage and the typed Arc slice still
reside in Rust.

The measurements use 15 triplets as above. Cost includes adapter
allocation. The file mix includes reading and opening real files and
excludes network, bind, listen and build. Intervals bootstrap paired
percent changes. RSS is the largest process high water mark in bytes.

| Work and raw samples | Calls per process | Rust ns | K ns | Paired change and interval | Repeat Rust change | RSS Rust / K / repeat |
|---|---:|---:|---:|---|---:|---|
| [Routing](oracle/route-cost.json) | 10,000 | 370 | 436 | +26.6% [11.1, 30.0] | +9.9% | 2883584 / 2752512 / 2867200 |
| [Response](oracle/response-cost.json) | 2,000 | 1836 | 15686 | +748.7% [706.6, 784.8] | -2.0% | 2850816 / 2801664 / 2818048 |
| [Request](oracle/http-cost.json) | 20,000 | 952 | 1116 | +13.5% [6.7, 20.7] | +1.2% | 3014656 / 2785280 / 3014656 |
| [File mix](oracle/asset-cost.json) | 2,000 | 108766 | 107200 | -7.3% [-13.7, 9.4] | -0.5% | 3325952 / 3244032 / 3309568 |

The file mix interval crosses zero. No comparison supports adoption.
Keep the writer gap separate from the file mix and profile the
allocation, validation and copying stages before changing the ABI.

## Sub-RFC for checked output segments

Can a K writer publish a bounded list of disjoint, borrowed spans
over a constant script, original HTML and escaped bytes? Require
the connection to retain every underlying buffer through the last
write. Test short buffers, invalid UTF-8 replacement and retries on
partial writes. Measure contiguous and vectored writers with identical
flush order, including the cost of a fallback for non-vectored sinks.

The initial sweeps of route, route_rows, response, http, assets and
serve rejected 220 of 240 faults. The added cases and bounds checks
rejected 16 more. Changing the end-of-input guard at route_rows:20
from or to and loops on an empty producer. I stopped the isolated
Node replay after 75 seconds. Count that separately as a timeout.
Three equivalent boundaries are in ../mutation-survivors.tsv.
The follow-up Wasm run added 18 invalid-completion probes to the
2,578 calls in the first full report. The initial Wasm size probe
reused a pending file request as the resolver's initial state and
got 0 instead of 1. The two controllers now receive separate state.

## Listener and publication

The [driver](oracle/live_cases.rs) compares 240 bind and publication
traces and twelve listener traces against the pinned functions. It
models OS calls, an opaque build session and a scheduler retaining
guards through saturation. It compares startup and shutdown order,
selected ports, error text, generations, routes, pages, diagnostics,
observations, retained files and cleanup. The first mock supplied a
vector where read_dir yields an iterator. Returning its iterator
fixed the harness. A Rust clock projection assumes Unix milliseconds
fit in u64. The reference formats u128. Windows shutdown sockets and
Windows path handling remain unverified. The Unix host owns the
mutex, reference counts and atomic guard decrement. The static web
session provider remains Rust.

The [live cost](oracle/live-cost.json) includes 500 runs of nine
builds over simulated completions and trace allocations per process.
Independent medians were 25.53 µs Rust, 18.65 µs K and 20.21 µs repeat.
The paired K change was +7.6% [-26.9%, +30.5%] and the repeat Rust
change was -12.1% [-39.4%, +23.3%]. Peak RSS maxima were 3227648,
3276800 and 3211264 bytes. Do not divide independent medians to infer
paired speed. This comparison is too noisy for adoption.

## Sub-RFC for a checked completion type

The listener and publication protocols both reject a stale operation
number before reading any result fields. Could the ABI expose a
move-only request token whose variant determines the payload shape
of the next call? Test double completion, abandonment and wrong
worker completions. Measure code size and overhead against the
existing numeric tags including a release build with checks enabled.

## Command and device selection

The command harness executes the pinned Rust bodies with recorded
host calls. Its 1,010 sessions cover refusal before the first effect,
single builds, multiple hosts, key sequences and cleanup after
partial startup. Finite K traces also exercise nonterminal polling.
A trace cannot establish liveness of a permanent headless session.

The simulator harness compares 12 bundle documents, 5 ambiguity
messages, 360 selections, 20 sorts and 480 prompt inputs. It calls
the pinned Apple library for the reference and selects reachable
functions from unchanged files in vendor/apple for the candidate.
The selection query distinguishes an absent environment variable,
a blank one and a supplied empty string. The automatic sweeps
rejected 40 of 40 changes each to interactive and lines. Command
rejected 38, then both survivors with short-state tests. Simulator
rejected 38. The two equivalent changes are in the root ledger.

Each cost file contains 15 triples. Times are independent medians
in ns per operation. Changes use paired samples, with a repeat of
Rust as a noise check. RSS gives the largest process peaks in bytes.

| Work per process | Rust / K / repeat | Paired K change and interval | Repeat change and interval | RSS in the same order |
|---|---|---|---|---|
| [1,000 simulated interactive sessions](oracle/command-cost.json) | 8735 / 11445 / 9408 | +15.26% [0.63, 64.97] | +2.50% [-17.85, 34.21] | 3375104 / 3375104 / 3358720 |
| [10,000 selections among four devices](oracle/sim-cost.json) | 479 / 1933 / 466 | +289.67% [214.06, 340.91] | -2.64% [-12.27, 18.09] | 2883584 / 2998272 / 2867200 |

Sessions include the cost of materializing traces. The device test
includes conversion of Rust objects into frames for the K ABI. Neither
measures a running simulator. Measure a retained inventory and sort
indices before recommending an interface change. Keep Rust in place.

## Sub-RFC for borrowed rows at the ABI

Can a call accept an array of checked, read-only views without copying
every runtime and device name into a temporary tape? Keep one owner
per inventory and forbid retaining any view or mutating the row store
until return. Test alias checks, empty rows and large row counts on
both targets. Compare end-to-end allocation, time and RSS against the
current encoder including its output conversion.

## Platform lifecycle

The two original runner implementations are compiled into the oracle
with scripted host completions. The candidate uses the same handles
and fault schedule. The 608 traces cover eight tasks, 19 fault choices
and four initial histories. Each trace checks subsequent operations,
including cleanup, along with errors and child and publication drops.
Ten more comparisons exercise generation paths. A path one byte
shorter than the required prefix trapped on eq_at. Guarding the length
also fixed a possible trap in the preview canonical path comparison.
Both have shorter-path cases. The runner sweep originally accepted five
of 40 changes. Short loans, stale completions, an inconsistent log
child, the generation limit and PID limits now catch all 40.

In the [mixed lifecycle benchmark](oracle/runner-cost.json), 1,000
simulated plans per process took a median 8653 ns per plan in Rust,
12956 ns in K and 8588 ns on repeating Rust. The paired changes
were +46.36% [14.86, 102.85] and -1.14% [-5.70, 21.22].
Largest process peaks were 3260416, 3309568 and 3211264 bytes.
Trace collection and conversion are included. Native signing,
simulator startup and actual applications are outside this mix.

## Sub-RFC for checked prefix comparisons

A predicate for a byte prefix should return false when the candidate
is shorter. Could a total starts_with operation provide the same
guard and comparison as the explicit checks? Test empty, truncated,
exact and longer names, varying the mismatch position. Compare the
release assembly and Wasm code size and require unchanged bounds
proofs before replacing explicit guards. Retain Rust for now.

## Apple device bridge

The CLI's K choice controller can now use the provider's pool merge,
inventory parsing, installation probes, remembered-device store and
launch steps. The provider files and its four Rust adapter fragments
are unchanged on disk. The temporary join binds them to the CLI ABI,
uses the public device and product types and skips the inherent
implementation belonging to the upstream Rust crate. Its is_booted
call goes directly to at_is_booted.

A rustc --test probe failed because the release graph uses panic=abort.
The separate provider comparison invokes all four original test bodies
sequentially in each arm. Only test attributes and function visibility
in the private harness change. These tests cover filtering, ranking,
persistence and PID parsing. The original CLI suite remains intact.
The controller still needs a resident publication from the platform
builder. Interactive device launch, log streaming and preflight cannot
be inferred from passing headless tests.

## Sub-RFC for shared component bindings

Two adapters currently import the same device record and retarget
the generated symbols to one library. Could a binding name an
existing module containing the identical declared type? Reject
layout-only matches and mismatched lifetimes. Compare link time,
binary size and FFI calls against the current single-library join.

## Web publication handoff

The [provider comparison](web-peer.json) joins the real
web/publication/entry.lsrk and tag.lsrk declarations with the complete
xcli_publish controller. Use python3 -B dev/oracle/web_peer.py from
the CLI root. Types come from the unchanged web/types.lsrk. Each test
runs a successful publish, a second attempt, then a successful recovery.
The middle attempt commits, refuses preparation, refuses output or
cancels. Check exact cache transfer, rejection of premature and double
close, and the two retained CLI generations. Four tests passed on all
three backends and Wasm. Both targets verified 74 sites and kept seven
runtime checks.

The published WebPublication requests still require a settled compiler
generation, prepared page and file handles, output receipts and asset
storage. The current web implementation cannot create these from
WebBuild. The comparison lends simulated handles. The live server
continues to request a real build from the Rust DevSession. Its
cache is private to web. Do not claim the comparison as an end-to-end
replacement or use the u32 provider generation as the CLI's u64 count.
See web/publication/NOTES.md in the upstream port.

## Retaining the watch path

The original sets compare paths by component. A metadata probe still
receives the first path spelling, so opening a regular file via
.input/ can fail when .input succeeds. Dropping the separator to
compute a map key lost this information. The key now determines
equality only. A target can retain a separate original byte string.
The K compactor moves those strings with their rows and reclaims
spellings as the corresponding memberships retire. A complete
observation replaces just one set. Nine new real filesystem steps
exercise overlapping targets and different spellings of one path.

A test that tried to bound the edit loan with take(n) failed LSR0105
and produced follow-on LSR1003 alias errors. The retry used an
eight-byte array for the short case and a separate full loan.
The release sweep rejected 35 of 40 changes. Seven additional Wasm
checks caught all five survivors, including the exact header boundary
and release through a short destination. That control passed 3,317
calls. The K tests also rejected four directed spelling changes.

The [repeat watch benchmark](oracle/watch-spelling-cost.json) uses
the earlier 150 captures over 64 files. The Rust, K and control
medians were 1315, 1405 and 1421 µs. Paired K change was -3.58%
[-8.47, 44.03] and control change was +9.98% [-26.12, 141.10].
Peak RSS was 3080192, 3260416 and 3080192 bytes. These wide intervals
leave the timing unresolved. The mix measures ordinary captures and
does not isolate the cost of a divergent path spelling.

## Sub-RFC for a mutable prefix

Can a bounded prefix of an exclusive loan keep its exclusivity through
one call and release it immediately afterwards? Reject overlapping
views, use of the parent during the call and return of the subloan.
Check empty, exact and short destinations against the current fixed
arrays on both targets. Count repeated bounds checks before extending
the syntax.

## Joined iOS runner on December 16

The dev runner and release packager exported the same symbol. The
runner now exports xcli_dev_ios. It retains the nine-word state and
the same transition table. A comparison against pinned Rust using
the full joined native archive matched all 618 cases. In the
[runner sweep](oracle/runner-sweep.json), the 39 runner-only tests
refused 35 faults and the dev check refused the remaining five.
[Individual changes](oracle/runner-mutations.tsv) include all 40
outcomes. The spelling change makes no performance claim.
