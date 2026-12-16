## For the lead

Line.refused now uses shared/client_log.lsrk. The K owner still stores
each page of triples and message bytes. The adapter lends a contiguous
array of SesClientPage and opaque owner handles. K chooses its growth,
the target page, the visible prefix and each lookup. The live comparison
matched 1,000,000 calls including the complete refusal transcripts.

Client still needs an API Answer projection that retains all variant
payloads, transfers a matching result to Engine and spells an unexpected
answer exactly as Rust Debug. The log accepts the resulting text but
cannot derive it from a foreign Answer. Session API request writes,
serde_json reply decoding and Engine conversions still run in Rust. Each message or checkpoint
must fit one u32 slice. The shared directory removes the aggregate
byte constraint.

For the isolated transport copy, please stage client_log.lsrk and root_choice.lsrk under
../shared in oracle/index.py prepare(), or set SES_SHARED to the
published shared directory. The regular joined build resolves imports
from their paths. The current session renderer includes transport.

For SES_TRANSPORT in checks/oracle/adapter, also link libline.a from
the native owner build and expose its generated host module and the
Send declaration in ses_bindings. The combined normal archive supplies
the ordinary functions. The current checks installer copies the adapter
files but its regular library has no native owner host module. Also link libframe.a and
export host_receive and host_problem from the generated frame module.
See oracle/run.py, oracle/registry.py and oracle/adapter/install.py.
The default group check now writes the live evidence into
$CARGO_TARGET_DIR/transport_k/evidence.json. Please read that output
in the isolated runner. The checked-in copy is a published snapshot.

under_session_root.canonical uses shared/root_choice.lsrk. The transport
adapter submits the ticket issued by ses_root_begin and returns the
contained flag after ses_root_finish. The two-argument ses_under_root
entry is available to origin/policy.lsrk. It shares the scanner with
the paged adapter.

At 89f75aab7a the full joined build encounters two unrelated name
collisions. host_edits/style.lsrk and hosting/replay.lsrk both define
ses_host_complete. inspect/studio.lsrk imports st_declared while archive
includes its body in the joined module. The session k-only target passes
the shared tests and then raises "selection has no joined vector renderer".
Please coordinate those names and register the remaining group renderers.
A separate scratch join of checks, archive, sources, waits, carriers,
transport, jobs, editing and origin passed on both targets. The eight
groups with registered renderers and the shared tests passed 1,893 cases
on native O3, sanitizers, Pilot and wasm32.
