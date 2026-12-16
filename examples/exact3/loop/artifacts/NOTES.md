## For the lead

Remove the eight artifacts placeholders from loop/coverage.csv when
integrating this directory. Keep LoPlan and LoGuard unchanged. Please publish a dispatch
snapshot lease keyed by LoPlan.snapshots, with generation, retain
on for_command, release after the last in-flight command and drop
on cancellation. A backing table of LoLease rows and a final
unlink request would allow removal of the Rust Arc<TempPath> owner.
The merge at 9103dc16d5 also has placeholders for inventory, policy and
storage. The first reported overlapping group is inventory. The lead
driver now handles the digest and BaseJsonStep staging.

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

Please publish lo_dispatch_step operation 4 for the recorded hourly
fixture. It needs the LoProcessorClass tag, quiet versus unmeasured
selection, a callback returning a LoOutput per reading and the resulting
LoCommand budget fields. The processor fixture supplies one reading
or three and tests the failure log separately. See repro/hourly.lsrk.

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
