# MCP port observations

The first slice is the numeric bound shared by list_contract_files and
check_source. Rust classified 94 inputs, including the two huge u64s in
tests/dev_preflight.rs. The optimized, sanitizer, Pilot and wasm32 replays
agreed. Each of four inclusive-boundary mutations failed. K needs one
u64 argument, a boolean and no heap. The oracle validates acceptance
through real sessions and Contract.
No timing conclusion follows from comparing those two different jobs.

On this host Cargo reports artifacts in several directories under build. The
first standalone rustc attempt reported E0463 for exact_agent_mcp and
serde_json. The harness stages Cargo's reported artifacts. Separate
stock and overlay builds must finish in sequence. Clang looked for
wasm-ld-21 and failed with "posix_spawn failed: No such file or directory".
The check links that name to the installed Rust toolchain's wasm-ld.

The session, commands, tools and preflight compile without the Rust tree
using ./check.sh k. Base 004 supplies JSON, UTF-8, integers, radix and hex.
The join strips imports and gives the embedded receipt codec private
visibility to avoid exporting the same symbols as the operation archive.
The original link reported "duplicate symbol: laser_op_to_hex" and
"duplicate symbol: laser_op_from_hex". The operation and Contract schema
files are unchanged. K holds one private McpCall because its boolean and
record calls cannot cross the schema-only import boundary.

The main actions are pure until publication. A K step consumes a validated
request, the session catalog and ordered effect completions. A result can
request one effect, return a reply, or suppress a notification. The host
grows a short loan and retries the same pure step. No effects occur during
retry. Snapshot and approval are separate, and approval triggers a new
snapshot before any write. The host has to keep the handles and completion
records alive. Count and audit changes publish after the final completion.

The initial native integration missed two residual calls to N where the
loop over keys should have called mcp_next. The three-arm build stopped
with "[LSR0102] unknown K function `N`". Both calls have been corrected.

## Dependency boundary

The e1c90be60 merge brought in base 004, including base_pull and
base_json_pretty. Removed the ad hoc error classifier and indenter.
The error vectors compare exact category text, byte column and line
with serde_json through handle_line. Two invalid surrogate cases reach
the same error category. The test set has no invalid Unicode input
through a Rust str. See [errors.rs](oracle/errors.rs).

The operation archive uses the K table generator, checked forms,
footprints, snapshots, probe, evaluation, authorization, receipt
verification and SHA. Its own Rust adapter presents typed views over
K. The common byte codec and text helpers are private under op_base_
during the operation join. A visibility-only change yielded a cache hit
with the old public symbols. The Rust link failed with "rust-lld: error:
duplicate symbol: laser_base_compare" and 12 other base names. The new
join leaves zero laser_base_ exports in that archive. The older receipt
helper disappeared in this merge, giving "[LSR0102] unknown K function
`op_digit`". Audit normalization now uses the base hex table.

Contract CLI has a frozen shared schema but lacks the required K APIs.
The local stand-in for mcp_progressive_tools is the immutable K table in
schema.lsrk. mcp_schema holds the separate development schema.
dev_preflight.lsrk implements the MCP part of diagnostic projection,
including path fallback, redaction, fix traversal, hole reservation,
summary truncation and local read-limit explanations. The workspace
policy still resolves paths, scrubs messages and accesses files. Rust
Contract supplies the compiler session, cache stats, hole and edit data,
manifest and all projection functions. A K-only build cannot perform
those host requests without a service. No alternate Contract type file
was introduced.

wire.lsrk walks compact JSON by byte offset and counts output lengths
on short loans. registry.lsrk uses decoded scalar comparisons for sorted
names and replacement. tools.lsrk contains the URL segment encoder and
typed effect spelling. K uses the base JSON reader at the frame boundary.
The Rust bridge stages typed values using serde_json::Value. K mcp_encode
writes the packets and K base_pull and base_unquote read them.
The borrow checker initially rejected probe temporaries with E0597
(`args`, `form` and `values` do not live long enough). The driver now
keeps all backing arrays alive across one snapshot for the entire probe.

## Evidence and gaps

The Rust reference runs all four pinned test files in a deterministic
order through oracle/harvest.rs. Its proxy delegates every operation to
the unmodified crate. The only path normalization in oracle/vectors.py
replaces a temporary workspace prefix containing a process ID and serial.
The original workspace escape assertions still run. Pinned tests supply
672 handle_line calls and two streams with nine replies. extra.rs adds
69 requests including bad cursors, late unknown keys, read failure after
approval, host refusals, encoded routes and budget failures.

Frozen inputs contain the final host completions and pre-publication
state for 750 replies. The actual Rust results are checked afresh.
Three-arm replay compares exact terminal bytes, including both copies
of structured tool results. The native integration also drives earlier
effect requests, compares inputs and terminal packets, and checks usage,
epoch and the latest entries in both queues after each handle_line.
It exercises registration, context replacement, live approval, read and
commit order, and queue eviction under the original assertions. The
three-arm replay alone cannot detect an incorrect earlier host call
that happens to give the same terminal input. It does not snapshot
every intermediate queue element or model I/O cancellation. Very large
host completions and allocation failure remain unmeasured.

Two workspace policy tests call Contract directly and have no MCP
inputs. The suite still executes both. The executable part of eval.rs
runs as a process. oracle/process.py compares both streams and status
for all six projections and error paths. There is no Cargo reverse
dependency. The real process consumer in exact-cli builds the overlay
binary and launches it through EXACT_AGENT_MCP.

A first severity mutation modified only the warning branch. The selected
error fixture passed all four tests in that mini-suite. The final mutation
targets the error spelling. The added mixed report checks severity for an unabridged warning when the following error does not fit.
Inverting the receipt guard on malformed input initially trapped in the
mutant ("bytes.at(16) out of bounds (len=16)"). The gate requires ordinary
false results on all three arms. It now inverts the guard on a valid
receipt and independently mutates the malformed-receipt error text.
Negative tests clone only each changed definition and its callers.
Each test has its own variant and the batch requires every named failure.
Mutation samples do not establish exhaustive branch coverage.

An indexed upper bound on the column loop produced "function 106 failed
Lean cutpoint check". Binding the offset to a local removed that error.
A second suffix function initially collided with the existing diagnostic
suffix helper ("mcp_suffix mutates dst. Use `edit dst:` at the call").
The CLI helper now has its own name. The compiler and linker reproducers
are in the lane BLOCKERS.md. No compiler changes were made.

## Initialized development ping

One measurement pairs 10,000 handle_line calls with 10,000 K calls on
the same ping after checking the initialization responses byte for byte.
Both paths parse UTF-8 and JSON, process the request, return an owned
string and compare it with the reference on every iteration. The K
side includes FFI, the caller's scratch loans, packet construction and
publication. It omits generic adapter tracing and the host effects a
ping never requests. The release Rust crate and optimized K archive
share one optimized Rust executable. After discarding the first pair,
the runner alternates order for eight recorded pairs. Compare the median
of within-pair K time divided by Rust time. The range shows the observed
spread, with no assumption of independent samples on the shared host.

| Run | Median Rust ms | Median K ms | Median ratio | Ratio range |
| --- | ---: | ---: | ---: | ---: |
| [Initial base 003](bench-initial.csv) | 3.253 | 7.812 | 2.394 | 2.348–2.430 |
| [Base 004](bench.csv) | 10.280 | 16.644 | 1.824 | 1.463–2.052 |
| [Same binary repeated](bench-repeat.csv) | 7.689 | 15.444 | 1.991 | 1.705–2.076 |
| [Completed MCP](bench-steer.csv) | 6.135 | 11.911 | 1.947 | 1.266–2.171 |

The repeat uses the same executable as the second row to check host
noise. The Rust median alone shifted by 2.59 ms. Cross-run differences
cannot be attributed to base changes. K took longer in every pair.
The counting allocator reported 12 allocations and 1,340 requested
bytes per Rust call, versus 7 and 1,520 for K including its driver.
These are cumulative allocation counts averaged per request. Stack
use, peak live bytes, RSS, compiler caches and startup are excluded.
The atomic counters also run inside the timed loop. Repeated parsing
and rebuilding the packet are likely costs. No profile separates those
from generated code, FFI and allocation. Keep shipping Rust in place.

## Completion on compiler 378c10b8

The earlier adapter had three partial source rows. The CLI now follows
K actions from argument parsing through directory and file predicates,
compilation, projection, pretty printing, output and exit. Development
setup and checks use mcp_workspace. K selects the policy limits, opens
the compiler session after policy creation, and chooses resolve or read
before requesting a check. These are requests against Contract handles.
The adapter translates diagnostics and calls Contract's scrub, edit and
hole APIs. The Contract service remains necessary for live use.

The registry stores a K-encoded catalog. mcp_catalog replaces one
validated section at a time. The operation form handles stay on the
host. Two independent K rings use a head and count plus loaned byte
slots. The ordinal lookup includes the head, so evicting from the
general ring leaves committed history intact. Rust retains declarations
and the as_policy lifetime conversion to pass four borrowed fields to
the operation adapter. K consumes the collection restriction directly
and operation K applies the execution policy. A Rust accessor lazily
materializes a VecDeque view until the next write. The host still
supplies typed handles, physical storage, snapshots and all I/O.

The joined units were checked for duplicate names, unresolved calls,
nonliteral eq_at needles, f32 arithmetic, Slice[i64], arena use and large
locals. The new compiler found no unresolved name. The old N and op_digit
calls had already been removed. The largest individual fixed locals are
540 bytes in MCP and 388 in operation. The test unit needs a 65,538-byte
frame, so its Wasm link reserves 1 MiB. The lexical check in oracle/join.py
is a regression guard for these source forms. It cannot infer the peak
stack of a chain of nested calls.

## Previous external mutation sample on 378c10b8

The earlier trials recorded kmutate's first pass at the default
seed over all twelve top-level implementation files. It sampled 40 edits
per file except schema.lsrk, which offered two. Each run checked an
unchanged copy first. The per-edit runner joins the copy, builds a native
archive and invokes the generated ABI. It checks the frozen Rust outputs,
all 94 numeric cases, 33 malformed or display cases, 67 additional
Rust refusal and precedence cases, the K tests and
the sequence of 1,805 packets. The latter is a regression trace from a
previous K run, including intermediate host requests. Only the Rust
outputs and reference state supply independent differential evidence.
The full gate checks the live trace again.

The earlier sweep at 44515fd31 exposed missing tests for exact report
fits, holes, Unicode truncation, registration errors, history bounds,
budget quantities and query packing. One draft expected an unchanged
operation to omit its configured handoff URL. The original reply
included it. The test now uses that URL. A short state test needed
its own 11-word array since take returned an immutable slice. The
initial replay script changed the 32 in u32 as well as the numeric
literal. It now skips type suffixes and checks ambiguous operator
positions separately.

The fresh sample includes a new draw for session.lsrk after the overflow
fix. Of 442 edits, 421 were refused immediately. Of the remaining 21,
13 were refused after adding tests. These exercise token boundaries,
escapes, absent fields, an exhausted output loan, initialization, commit
epoch saturation, invalid JSON-RPC IDs and invalid UTF-8. The operator
in the ID guard was checked at each of three positions. Eight edits are
[equivalent](mutation-survivors.tsv) at this pin. The table also retains
previously sampled equivalents, updated to the new line numbers.
Revisit the capacity cases if the general and commit rings diverge.
A kmutate refusal can include a build failure or trap. The separate
36 seeded negative checks require explicit test failures. The sample
does not establish exhaustive mutation coverage.

## Clean-checkout audit on 378c10b8

The runner takes the compiler revision from K_PIN or LASER_PIN, plus
EXACT3_PIN and the output of rustc --version. It checks the latter
against the workspace toolchain file. Cargo's compiler-artifact messages
supply both library and executable paths. The reference and overlay runs
resolve their CLI executables separately. All generated files and run
evidence go to scratch. The checked-in evidence is copied separately.

The Linux x86-64 run extracted git archive d7a5f503c. It first built K
with RUST_TREE and EXACT3_BASE unset. The full check used the pinned
Rust tree, the existing offline Cargo cache and a fresh harness output
directory. Both runs had the lane variables unset. Paths, file hashes,
symlink targets and modification times for 22,112 archive entries
matched before and after. No macOS arm64 host was available for this
run. The temporary workspace path in frozen JSON is a normalization
marker for the original escape test. It is never opened by the runner.

The initial diagnostic build reached 101 of 102 MCP functions in the
mutation runner. Only the live adapter had exercised mcp_entry. Added a
byte-for-byte audit row test. A separate native run now adds entry
markers in a scratch copy of generated C and requires all 102 MCP
functions to execute. This measures reachability on the combined
fixtures. The normal native, sanitizer, Pilot, Wasm and integrated
builds run without the markers.

The previous wire integer loop used wrapping arithmetic. Use the shared
checked base_integer parser even on direct calls outside a canonicalized
packet. The adapter bounds ingress before the slice ABI and checks audit
counts and typed identifiers before conversion. A sequence increment
that exceeds u64 used to wrap in K. The pinned Rust test build panics on
addition overflow. mcp_log and mcp_publish now refuse before writing.
The adapter reproduces the panic, including its message. This agrees
with Rust's checked profile. The release profile with overflow checks
disabled would wrap on that unreachable-in-practice increment.

The 67 new Rust results cover competing refusal reasons, valid requests
at a limit, negative and fractional counts, numbers beyond u32, multibyte
cursor and source bounds, missing operations and receipt lengths. They
run from initialized sessions before any external effect. The separate
public-view test checks registration order, policy borrowing, schema,
workspace and cache accessors, and budget round trips on both APIs.

## Previous result on 378c10b8

The previous run recorded native and wasm32 builds and 2,274
Lean-approved sites out of 2,866 in the joined MCP source. The other
592 remain residual. Of 174 functions, 75 are fully verified. This
includes vendored helpers used in the join.

All 959 tests passed on Native -O3, ASan/UBSan, Pilot and Wasm. The
count comprises 750 session outputs, 21 malformed inputs, 12 error
displays, 67 refusal and precedence cases, 108 private and boundary
checks and one grouped comparison over 94
boundaries and seeded values. Four separate limit mutants and 32
independent variants were refused. The batch reports 5/37 passed,
meaning the five unmodified controls succeeded and all 32 variants
returned false on each arm. The gate requires the exact failed names
and outcomes. It returned success.

The native overlay ran 19 original tests (8 development, 1 evaluation,
6 hardening and reads, 4 MCP), two supplemental tests, one adapter
overflow test, 21 process
comparisons and both exact-cli delegation tests. Live replay matched
750 terminal responses across 1,805 steps. The unmodified source files
and test links were checked against the selected Rust tree. All ten
[coverage rows](coverage.csv) have rung 3 evidence. All six source
rows have a K implementation (3,566 lines at the pin). Four Rust test
rows cover 2,975 lines. This measures MCP at the service boundary above.
The subsequent independent audit confirmed the coverage rows and found
four gaps discussed in the [response](AUDIT-RESPONSE.md).

## Independent audit and compiler update 3

The [audit response](AUDIT-RESPONSE.md) describes the four findings,
the red tests before the fix, and the changes in coverage. The direct
ABI previously trapped on commit usage overflow. The Rust public
session normally refuses the transaction first. All four commit
counters now saturate on publication. The audit sequence has separate
checked arithmetic and failure behavior.

The [new mutation sample](oracle/mutations.tsv) uses the default seed
on all 13 implementation files. The native comparison first refused
467 of 482 edits, with zero timeouts. The augmented comparison refused
another eight. Rechecking every occurrence of the modified operator
on session.lsrk line 218 took three separate runs. Seven equivalent
edits are explained in [mutation-survivors.tsv](mutation-survivors.tsv).
The new transport equivalence changes a negative-width check to include
zero. Punctuation, quoted strings and numbers always have positive
width on success. Failures have negative width.

During development an early rustc invocation selected incompatible
serde_core instances (E0277). The runner now prefers the target profile
when Cargo supplies both build and target libraries. Another draft
collided with the original CLI helper named run (E0428). The capture
entry has its own name. The generated in-process test omits Serialize
derives in its adapter build, compares both byte streams separately and
supplies empty stdin to the CLI. Original processes still exercise the
unmodified Rust binary. Timings in the earlier section predate the K
transport conversion and should only be used as a historical baseline.

The [evidence](evidence.json) is from a clean Linux x86-64 git archive
of 155d250db with Laser 2f0700f0 and Rust 1.100.1 at Exact3 fa6a2bcc.
Standalone K passed with the workspace and lane variables unset. After
the full check, all 30,224 paths, symlink targets, file hashes and
modification times matched the initial inventory. macOS arm64 was
unavailable. Cargo reused the lane's offline dependencies.

* Lean approved 2,302 of 2,902 sites with 600 residual. Of 176 joined
  functions, 75 were fully verified. The diagnostic build reached 104
  of 104 MCP functions.
* Native, ASan/UBSan, Pilot and Wasm each passed 976 tests. There were
  750 outputs, 21 malformed frames, 12 displays, 67 refusals, 125 other
  direct tests and one grouped comparison of 94 numeric inputs. All 38
  deliberate faults failed as expected. The batch passed seven controls
  and refused 34 faults. The other four faults each failed one test.
* Each of five generated input families matched one million times.
  The intact overlay passed 19 original tests, two supplemental tests,
  one adapter overflow test and two exact-cli tests. The live comparison
  matched 750 replies and 1,805 steps.
* Returning None at frame entry failed all four MCP cases and six of
  eight development cases. Both Contract-only cases still passed.
  Skipping the CLI failed the evaluation case. Both deliberate failures
  exited 101. All 21 CLI process comparisons passed before the bypasses
  and after restoring the binary.
