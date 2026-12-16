# Session workers and paint ingress

The session actor owns one handle registry. The ingress mutex owns a
single previous edit. These private owners lend no bytes across an
actor send. The shared types in [the plan](../PLAN.md) stay unchanged.

| Rust owner or operation | K entry points | Lifetime |
|---|---|---|
| Handles::start, verify | ses_handle_valid, ses_handle_key, ses_handle_start | One-based ticket assigned on insertion. The K table owns key and host bytes, the lexical index and admission order. |
| Handles::blocked, blocked_host, list | ses_handle_blocked, ses_handle_info | Use the first running handle in lexical order. No read consumes a handle. |
| Handles::finish | ses_handle_finish, ses_handle_elapsed | Retain verdict state and monotonic completion through session close. Wall-clock elapsed time saturates at zero. |
| Handles::wait, deadline | ses_handle_wait, ses_handle_deadline | Check the key before the one-day limit. Leave work live on a miss. |
| Handles::wake, Drop | ses_handle_wake, ses_handle_message | Consume each sender once. Compact parked rows in insertion order. A result at the bound wins. |
| Queue::offered, declaration | ses_paint_offer | Select direct web edits. Read or reuse the parsed design according to the host and predecessor lifetime. |
| Ingress::send, barrier | ses_paint_record, ses_paint_barrier | Compare the full host and target, including optional test ID presence or resolved declaration path and byte span. A barrier drops the predecessor. |
| Permit::change, publish, superseded | ses_paint_publish | Claim preparing once using a host atomic operation. Supersession cannot revoke a publishing permit. |

The Rust bridge supplies clocks, backing loans, threads, stage files,
channels, locks and the weak reference. It projects operations, work
metadata, verdicts and refusal codes. Host record decoding, style
literal validation, design path resolution and the Forma index remain
outside the K slice. The iOS test requires a dedicated simulator.

## Verification

Run the crate check for the unchanged session tests and dependent,
including the separately ignored hourly web test. The standalone
`./jobs/check.sh` builds both targets, regenerates 61 Rust observations,
runs the portable cases, compares one million generated inputs,
omits each of 15 bindings in turn and tries 28 seeded faults.
`./jobs/check.sh replay` needs only the K sources and saved inputs.
`./jobs/check.sh bench` alternates Rust and K on the same host names.

The key and wait loans use u32 lengths. An incomplete output string
publishes no bytes. The reserved empty-deadline value is u64::MAX
nanoseconds. The adapter assumes a session lasts less than 584 years.
A key must be unique. Keep the sender list in the same order as the
wait rows. Drain a scan to its terminating zero before appending.
Every paint target refers to a standalone Forma file with source ID
zero. Only the path and three nonconstant span coordinates are stored.

The Rust probes live in child modules appended to copies in scratch.
They preserve the original private owners. A failed wait's changing
elapsed time is normalized to 42 ms after checking the decimal suffix.
The clock subtraction runs separately in K. The snapshots replace
the absolute design directory with the basename for portable replay.

## Integration contract

The following additions specify the remaining interfaces for the jobs lane.
The lead's [shared providers](../EXPORTS.md) define the layouts.

| Rust item | K interface | Owner and release |
|---|---|---|
| Verify { app, dir, depth, states, merge }, Handles::verify | SesVerifyCall, ses_jobs_verify, ses_jobs_verified, ses_jobs_bounds | The worker receives a path and copied optional limits. The session keeps the directory. A missing verifier precedes a missing app. |
| Handles::start | SesOpenWorker, ses_jobs_open, ses_jobs_opened | The detached task goes back to Running on stage failure or into the worker on success. A panic needs the task checkpoint. |
| Handles, Work, Handles::finish, list | SesWorkRecord, ses_jobs_admit, ses_jobs_complete, ses_jobs_result | The actor retains one record at each ticket. The host lends directory and verdict slots until drop. |
| Wait, Handles::wait, wake, Drop | SesWaitSender, ses_jobs_sender, ses_jobs_take | One send right per wait. Transfer on terminal decision before sending even if disconnected. Retain with parked rows. |
| Handles::join | ses_jobs_join | Consume threads in launch order, including panicked workers. |
| Permit, Permit::default, publish, superseded, Drop | SesPermit, ses_jobs_permit, ses_jobs_claim | A generation and the complete claim live under the same lock. A predecessor cannot revoke a published edit or claim a reused slot. |
| Edit::Style, Edit::Token, Queue::declaration | ses_paint_offer, SesDesign, ses_jobs_design, ses_jobs_cache | An edit transfers its typed payload to the actor. The queue retains the path and name index through matching live offers. |
| Ingress, Ingress::new, send, barrier | ses_paint_record, ses_paint_barrier, ses_jobs_cache | Start empty with an optional app path. Serialize predecessor replacement and posting. A barrier releases the index and predecessor. |
