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
| Queue::offered, declaration | ses_paint_offer, ses_jobs_lines, ses_jobs_parse, ses_jobs_index, ses_jobs_resolve | Select direct web edits. Read or reuse the parsed design according to the host and predecessor lifetime. |
| Ingress::send, barrier | ses_paint_record, ses_paint_barrier | Compare the full host and target, including optional test ID presence or resolved declaration path and byte span. A barrier drops the predecessor. |
| Permit::change, publish, superseded | ses_jobs_permit, ses_jobs_claim | Hold the cell lock through the generation check and writeback. Supersession cannot revoke a publishing permit. |

The Rust bridge supplies clocks, backing loans, threads, stage files,
channels and locks. It projects operations, typed payloads, verdicts and
refusal codes. The editing group still supplies style validation in
Rust. The adapter lends borrowed JSON children to ses_jobs_field.
A SesJobsEdit holds presence bits and the selected variant. K decides
whether to descend, ignore a field, borrow a string or refuse. The
adapter materializes only the final operation chosen by ses_jobs_edit.

On a miss, ses_jobs_manifest reads the entire app.json loan before
selecting a path. ses_jobs_roles projects the kernel role vocabulary.
K parses the Forma bytes, builds the index and resolves names to spans.
ses_jobs_cache chooses the backing slot or requests release and a read.
The iOS test creates and deletes dedicated simulators outside the lane.

The private [payload record](jobs_rows.lsrk) borrows handle and host
ranges from the admission index. The adapter lends initialized backing
bytes. ses_jobs_attach binds these ranges once. ses_jobs_store accepts
consecutive parts of a directory, URL, stage, verdict text or checkpoint,
including a present empty checkpoint. It records stage time with the
stage. ses_jobs_directory writes the verifier directory component.
The record uses u64 offsets and lengths across u32 loans. The primary
key index and actor ticket count still have u32 limits.

## Verification

Run `./check.sh` from this directory with the lane environment and
`RUST_TREE` set to the Exact3 pin. It verifies and builds both targets,
checks 68 observations from the stock bodies, runs generated comparisons,
replays K, checks seeded and sampled mutations, then runs the unchanged
session suite, exact-session-verify and the hourly browser case on each
implementation. Only a separate test build adds probes to the modules
and faults to the generated bindings. The scalar ses_paint_publish
remains available to host_edits and has a direct ABI test.

Use `./check.sh k-only` for both K targets or `./check.sh replay` for
the three Laser test arms. The `portable` mode adds the native probe
and mutation checks. The `bench` mode alternates Rust and K on the same
host names. The harness has 1,552 lines of Rust and Python plus 424
lines of K test sources. The adapter directory has 1,270 lines including
fault probes. None count as ported source.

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
| Handles, Work, Handles::finish, list | SesWorkRecord, ses_jobs_admit, ses_jobs_complete, ses_jobs_result | The actor retains one record at each ticket. The row owns references into key and metadata bytes. Only JSON and diagnostic values remain foreign. |
| Wait, Handles::wait, wake, Drop | SesWaitSender, ses_jobs_sender, ses_jobs_take | One send right per wait. Transfer on terminal decision before sending even if disconnected. Retain with parked rows. |
| Handles::join | ses_jobs_join | Consume threads in launch order, including panicked workers. |
| Permit, Permit::default, publish, superseded, Drop | SesPermit, ses_jobs_permit, ses_jobs_claim | A generation and the complete claim live under the same lock. A predecessor cannot revoke a published edit or claim a reused slot. |
| Edit::Style, Edit::Token, Queue::declaration | ses_paint_offer, SesDesign, ses_jobs_design, ses_jobs_cache | An edit transfers its typed payload to the actor. The queue retains the path and name index through matching live offers. |
| Ingress, Ingress::new, send, barrier | ses_jobs_path, ses_paint_record, ses_paint_barrier, ses_jobs_cache | Start empty with an optional app path. Serialize predecessor replacement and posting. A barrier releases the index and predecessor. |
