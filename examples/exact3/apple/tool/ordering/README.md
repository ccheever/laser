# Apple launch ordering

The ordering group owns apple/tool/src/build/order_file.rs. All Rust
tests stay in place. Run `./check.sh` with the port environment and
RUST_TREE set. Use `./check.sh bench` for the paired baseline.

| Rust surface | K counterpart | Owner |
| --- | --- | --- |
| MAX_ORDER_FILE_BYTES, ORDER_FILE_ENV | at_ordering_limit, at_ordering_env | K constants |
| ValidatedOrderFile, Clone, Debug, Eq, PartialEq | AtValidatedOrderFile, frozen bytes and ordered span list | Validation job transfers the immutable buffers on success. Rust projects the public Vec and String types and their derived traits. |
| parse_bytes | at_validated_order_file_parse_bytes | K checks bytes and selects spans. Only success publishes the list. |
| load | at_ordering_load | K requests metadata and read and checks both sizes. |
| symbols, bytes | AtValidatedOrderFile.symbols, .bytes | Read-only loans from the validated value |
| stage_private | at_ordering_stage | Stage job owns the candidate, retries and write cursor. The host supplies pid, atomic nonce and OS primitives. |
| StagedOrderFile, path | AtStagedOrderFile, .path | Stage retains path and ordered symbols through release. |
| linker_args | at_ordering_args | K emits arguments in order into an exclusive buffer. |
| verify_link_map | at_ordering_read_map | K requests map bytes before checking the staged symbols. |
| Drop | at_ordering_release | Stage requests one unlink on release. |
| stage_optional, stage_if_configured | at_stage_optional, at_ordering_configured | Build owns the optional stage. K decides whether to load and when to publish arguments. |
| append_link_tail | at_append_link_tail | Build retains the prefix if staging fails. |
| verify_link_map_order | at_verify_link_map_order, at_ordering_window | K owns the live address index and first failure. |

The host executes one requested primitive per completion and keeps OS
objects and Rust ABI values alive across calls. All algorithm scratch
dies with the call. No shipping change is proposed.

Primary workloads are order parsing, map verification and their combined
path through the public adapter. Compare alternating paired elapsed times
with the original optimized Rust and a repeated Rust noise control. Report
median K/Rust, a paired bootstrap interval and memory. Require an interval
wholly below one on each workload before proposing adoption.

## Calls for the link group

Start with 18 zeroed u64 cells and a generation in cell 0.
Use one outstanding operation per job. Cells 0–8 follow AtJob, 9–16
follow AtRequest and 17 counts issued candidates. Inputs, temporary
buffers and the candidate must stay alive through completion. Return
eight AtCompletion cells to `at_ordering_resume`. Echo the first four
request cells, pass the result (all ones on OS failure), errno, a
classification (1 exists, 2 interrupted, 3 regular) and byte count.
The returned operation must equal cell 11. Return 99 rejects a malformed
or stale transition without consuming the pending request. Zero ends the
job. A nonzero cell 4 selects the message and cell 13 selects the path
(0 input or 1 candidate). Cell 8 is 0 absent, 1 order
bytes, 2 map bytes or 3 a retained stage.

* Call `at_append_link_tail` with suffix false and the output directory.
  Split into eight fields at the first seven NULs. Append immediately.
* Start `at_ordering_configured` for environment lookup (24), or
  `at_stage_optional` for an explicit path. Stat (4) follows links.
  Read (8) returns the entire file or its error. Parse the transferred
  bytes, retaining start and length pairs only for a positive return.
  Retry with larger scratch on -7. Other negative values select the
  validation message by magnitude. On -5 the first pair is the trimmed
  malformed line. The validated value can lend its bytes repeatedly.
* Start a fresh `at_ordering_stage` on validated bytes. Create parents
  (6), obtain a pid and nonce (28), call `at_ordering_candidate`, then
  exclusively create (2), write (13), flush (17), close (3) and unlink
  (9) only as requested. K tracks short writes and cleanup. Retain the
  published stage and symbol list until `at_ordering_release`.
* Use `at_ordering_args` for four staged arguments. Finally call
  `at_append_link_tail` with suffix true and the executable for two.
  Each writer returns the written length or negative required length.
  A zero result from these nonempty writers means invalid input or a
  failed allocation. Discard unpublished work on a trap.
* Start `at_ordering_read_map` and pass the bytes to
  `at_verify_link_map_order` with the name pool and span pairs. Return
  1 means missing and 2 means inverted. Detail cells give the index
  and the two addresses. Use message codes 7 and 8 respectively.
  Return 3 rejects bad ABI input and 4 means failed allocation. An
  optional fourth detail cell reports the distinct count on nonempty
  requests. Repeated names share a row, retaining every order position.
* When the map, pooled names or number of span cells exceeds u32,
  start seven zeroed u64 cells for `at_ordering_window`. Lend the map
  and current name from offsets 0 and 1 of the state and the prior
  name from its start. Cell 6 selects the current name. Tell K which
  slices reach their ends. Use at least 12 map bytes and four name
  bytes unless final. On 3, lend new slices at the updated offsets.
  On 0, 1 or 2, use the same verdict as above. For 2, cells 3 and 2
  are current and previous addresses. Status 4 rejects a short loan.
  K restarts at byte zero per request and can reuse the last match
  for an adjacent repeated name fully contained in the loan.

## Reproduction and scope

The default check builds the native library and Wasm replay, checks
the newest base snapshot and the Debug escape table, checks both
map paths and order parsing on one million inputs each, exercises skipped entries, harvests both Cargo
examples in a scratch copy, checks fixture replays and mutations, then
installs the runtime adapter only in that copy. A failed integration
suite stays in evidence.json and fails the command. The one excluded
library test sends SIGTERM to PID 1. The adapter targets Unix paths.

Use `./check.sh differential` for rungs 1 and 2 alone. It writes
`$CARGO_TARGET_DIR/ordering/evidence.json`. The default run also
updates the group copy for the lead. To preserve a clean working
tree, set ORDER_EVIDENCE to a scratch file. For a group-only clone,
set AT_BASE_SNAPSHOTS to the snapshot directory. The full checkout
uses the sibling tree automatically.

The check verifies the source and test digests of recorded sweeps in
`oracle/sweeps.json`. On a changed implementation or test, rerun
`bash oracle/mutate.sh map format stage` with just the affected unit
names in the sourced build environment. For each, use
`oracle/audit.py`'s record function on the new TSV. Reconcile any
survivors with `mutation-survivors.tsv`. The launch fixture sampler
is in `oracle/launch_mutations.py`.

Run `./check.sh build` for the K archive and committed ordering replay
without the Rust source tree. The production order file lists only K
files. Use `./check.sh bench` for the raw paired samples. See
[research.md](research.md) for workloads, results and missing evidence.

The Cargo integration is a group overlay. The Rust order module is
replaced up to its unchanged test module. Dependent tests can pass
without calling ordering. The separate bypass probe exercises each
export, including both constant and size access. The fixture program uses the actual encoded plans, two target graphs,
schema inputs, manifest JSON and the launch tests' hook and plan inputs.
The Rust oracle supplies the compiler, ledger, schema source and expected
observations. Fixture code and scaffolding earn no production credit.

Scaffolding counts are physical lines. Rust files in oracle/adapter
total 257, including the build and constant projections. Other Rust
oracle, probe and benchmark files total 1,120. Per-file counts are in
evidence.json. The Rust source, generated bindings, replay vectors,
vendored dependencies and test drivers earn no production credit.


## Launch replay

The launch checks live only under oracle. To harvest the two original
Contract literals, launch.py adds a test sibling to the disposable
crate, invokes the original private functions and removes the sibling
and link script before the integration suites. The pinned Rust checkout
stays untouched. The harness never sends expected results into the
generated differential API.

* manifest.lsrk uses the vendored base snapshot to parse the original JSON. K holds the
  decoded bytes, container ranges and ordered world rows in arenas.
  It checks the schema declarations, evaluates the launch setting,
  and returns a diagnostic or requests compilation. A valid manifest
  reaches the missing source. A bad launch setting fails earlier.
* options.lsrk creates the plist fields from the bundle identifier,
  manifest and option flags. It keeps declarations in insertion order,
  deduplicates registrations with ASCII case folding and preserves
  repeated query schemes. Apple stamp writes the complete XML.
* hooks.lsrk examines plan strings, router presence, route counts and
  binding rows, then emits the Swift declarations observed by these
  tests. The oracle checks the negative assertions against the full
  Rust output before comparing the selected declarations byte for byte.
* observe.lsrk exposes the native differential over manifest bytes and
  arguments. Its output includes the launch result, ordered world fields
  or their error and the rendered XML. The checker skips each new entry
  independently and requires a mismatch at the corresponding comparison.

The scope is the four launch tests. This group provides no general
Swift emitter, Contract compiler, full app schema validator or build
pipeline. A replayed row gives no production credit to those modules.
The standalone build also runs the committed fixture vectors without
Cargo. The two current Cargo graphs are added by the full check.
