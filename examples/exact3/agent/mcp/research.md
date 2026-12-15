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
Rust serde_json still moves typed host data to and from compact packets.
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
targets the error spelling. Warning-only formatting remains weakly tested.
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

## Result on the pinned tree

[Evidence](evidence.json) records native and wasm32 builds and 2,206
Lean-approved sites out of 2,780 in the joined MCP source. The other
574 remain residual. Of 167 functions, 72 are fully verified. This
includes vendored helpers used in the join.

All 789 tests passed on Native -O3, ASan/UBSan, Pilot and Wasm. The
count comprises 750 session outputs, 21 malformed inputs, 12 error
displays, five private checks and one grouped comparison over 94
boundaries and seeded values. Four separate limit mutants and 32
independent variants were refused. The batch reports 5/37 passed,
meaning the five unmodified controls succeeded and all 32 variants
returned false on each arm. The gate requires the exact failed names
and outcomes. It returned success.

The native overlay ran 19 original tests (8 development, 1 evaluation,
6 hardening and reads, 4 MCP), one supplemental test, 21 process
comparisons and both exact-cli delegation tests. Live replay matched
750 terminal responses across 1,805 steps. The unmodified source files
and test links were checked against the selected Rust tree. All ten
[coverage rows](coverage.csv) have rung 3 evidence. The three complete
source rows cover 1,819 lines. Contract services and Rust storage account
for the partial status of the other three source rows (1,747 lines).
Four Rust test rows cover 2,975 lines. No independent review was run.
