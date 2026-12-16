## For the lead

Remove the eight artifacts placeholders from loop/coverage.csv when
integrating this directory. Keep LoPlan and LoGuard unchanged. Please publish a dispatch
snapshot lease keyed by LoPlan.snapshots, with generation, retain
on for_command, release after the last in-flight command and drop
on cancellation. A backing table of LoLease rows and a final
unlink request would allow removal of the Rust Arc<TempPath> owner.
At 2eb275736a the first overlapping group is artifacts. The joined
build separately fails on replay.lsrk line 5, missing json.lsrk.
In group_source, route imports of json, pull, radix and ignore from
replay and trace through process.lsrk when the copy matches process's
vendor/base. The separate probe in oracle/children/join.py tests this
in scratch. The lead's combined check and source files are untouched.

The production module imports the common lo_digest and lo_output_fold.
The former replaces the local workspace digest frame. Plan::execute
uses the frozen six-word LoOutput table in arrival order, with row zero
for the total and each subsequent row holding the next result. Its log
word identifies the corresponding run. The adapter retains the real log
bytes. Documentation folds with timed false. If a time sum overflows,
the table is unchanged on refusal. The adapter checks Rust overflow
behavior before retrying the fold with wraparound enabled.

The joined process module already exports base_pull, base_quote and
base_unquote from its base snapshot. Artifacts now imports them from
that module with lo_process_shell. Standalone checks assemble these same
sources from the unchanged local copies. No import rewrites requested.

Operation 3 takes two little endian u64 byte lengths followed by checkout
root, literal manifest and NUL-separated tracked names. Operation 6 takes
UTF-8 script bytes. Operation 4 has no input. State words 16 through 19
are phase, saved length or first error, prior stat error or cancellation,
and operation. A new call needs 20 zeroed words. Stat completion value
is is_file with canonical bytes. Spawn returns locate output or an opaque
process result. Callback 20 drains nested groups. The standalone build
stages the actual process functions lo_process_put and lo_process_shell
from unchanged copies of commands and effects, plus the JSON sources.

The dispatch request from the earlier commit is resolved at
2eb275736a. The recorded settings and callback readings use the
published processor, setting, sampling, readings and step entries.
The original fixtures and worker callbacks stay in the Rust test.

Please expose a streaming digest interface or a digest continuation
record for the two length-framed spans in workspace_directory. A loan
for the whole framed message drops the last 25 possible input sizes.
The isolated guard in repro/digest.lsrk demonstrates the bound.

## Interfaces for units and dispatch

Import lo_artifacts_key, lo_artifacts_relative, lo_artifacts_directory,
lo_artifacts_steps, lo_artifacts_option, lo_artifacts_policy and
lo_artifacts_identify from artifacts.lsrk. Their span layout, result
codes and allocation model are in README.md. Apply mismatch before
calling key. Caller-owned plan fields must retain the key bytes.
The private_targets input is one partitioned list per job in tier
order. The projected pool names come from Dispatch::early_targets.
Its emptiness is meaningful. The caller keeps both input buffers alive
until copying out the name/ID pairs.

## Combined staging probe

The probe in oracle/graph.py uses the current lead's module assembly
and record exercise in scratch. It does not skip or replace the lead
ledger check in the actual combined command. Before the new shared
modules landed, the earlier graph required a local BaseJsonStep import
fix and routing of JSON exports. Those workarounds are retired.


## Interfaces for replay and trace

Replay can use lo_artifacts_policy bit zero for undeclared,
lo_artifacts_key for Plan::key and lo_artifacts_directory for
workspace_directory. Suppress the key for a mismatched workspace.
For trace, lo_artifacts_environment emits a removal for
EXACT_TEST_BOOTED_SIMULATOR and the simulator reservation flag.
lo_artifacts_script with mode 2 emits the tested xcrun wrapper.
Its simctl create and boot cases exit 125 without a reservation.
The wrapper keeps the trace path and invokes the inherited tool on
success. There is no separate lo_artifacts_simctl query.
