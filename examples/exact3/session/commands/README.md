# Session commands

This directory covers the commands row in [PLAN](../PLAN.md). The table
gives the target interface. The live overlay implements parts of these
commands. No row represents a standalone K handler for a Rust Request. [Coverage](coverage.csv) records actual evidence.
The request supplies borrowed arguments. Command state is per invocation.
No transient borrow may survive a client call. The resident alone owns the
checkpoint. A pre-attachment refusal has none, a later refusal uses the
last observed one. The caller releases the client on either return path.

| Rust in session/src/cli.rs | K counterpart | Owner and lifetime |
|---|---|---|
| authored_test | ses_cli_authored_test, ses_cli_summary | Command owns suite ordering, test names, rows and findings. Driver owns each temporary app. |
| open | ses_cli_open | Request chooses engine or named handle before launch. |
| press, type_text, back | ses_cli_input | Command resolves a node where needed and observes one input through settlement. |
| scroll | ses_cli_scroll | Request decodes motion and reads the last turn's position. |
| clock | ses_cli_clock | Request decodes a bounded seek or settle. |
| clock_time | ses_cli_fold, ses_cli_clock_time | One accumulator per read of borrowed ordered turns. |
| show | ses_cli_show | Command holds texts and optional selection until publication. |
| requests | ses_cli_requests | Command borrows work in release order and appends engine calls. |
| answer | ses_cli_answer, ses_cli_capability, ses_cli_delivery | Command chooses body or failure and selects the first matching capability. |
| wait | ses_cli_wait | Request owns option choice. Waits owns compiled state and evaluation. |
| inspect | ses_cli_inspect | Command checks the inspected range against a leased source. Inspect owns lookup and provenance. |
| set_token | ses_cli_set_token | Command owns dial validation and diff presentation. |
| set_style | ses_cli_set_style | Command selects set or remove. Host or resident applies the edit. |
| undo | ses_cli_undo | Command selects the host and requires a place and inverse. |
| reopen | ses_cli_reopen | Command publishes URL and optional text verification after acceptance. |
| style | ses_style_read | Inspect owns the read through publication. |
| close | ses_cli_close | Command aggregates closed hosts and ordered findings. |
| not_saved | ses_cli_losses, ses_cli_not_saved | Command splits counts and writes losses and warnings in order. |
| turns_recorded | ses_cli_turns_recorded | Request chooses last, since or at. Record stays borrowed. |
| why | ses_cli_why (planned) | Request routes a property to inspect or reads the journal. |
| leases | ses_cli_leases | Request reads the machine registry without reclaiming a lease. |
| verify | ses_cli_verify | Request owns wait budget and missed-handle fallback. |
| handles | ses_cli_handles | Command borrows ordered handle rows for display. |
| open_host | ses_cli_open_host | Worker owns before/after tickets and publishes a single checkpoint. |
| lookup, provenance, select, deselect | ses_lookup, ses_provenance, ses_select, ses_deselect | Re-exports owned by inspect. |
| checkpoint, studio | ses_inspect_checkpoint, ses_inspect_studio | Inspect owns the Studio projection. |

The five test paths stay Rust. Helpers supply the proxy, app copies,
walks and envelope checks. They have no independent command implementation.

## Current ownership

The six files in sources.order contain 587 lines of K. The implementation
uses the shared SesRequest and SesCompletion records in the lead's types
module and the byte-identical [base snapshot](../../base/snapshot/007).
There are 43 exports. Rust calls 39 directly and K calls four inside the batch operations. The adapter installs them in a scratch copy
of `session/src/cli.rs`. Shipping Rust and its tests are unchanged.

* [Options](options.lsrk) owns the bounded clock and pixel conversions,
  ticket parsing, Wait selection, answer validation, token dial and style
  choices, handle selection, range and verification budget. The ready-line
  parser returns a checked span after trimming Unicode whitespace.
* [Clock](clock.lsrk) updates the accumulator. [Row scans](rows.lsrk)
  fold up to 64 projected turns per call and locate the first refusal.
  Each page carries the prior time forward. Rust projects the cause,
  verdict, ticket and milliseconds without an extra heap allocation.
  The native oracle compares all bits including signed zero and NaN
  payloads. The signaling NaN regression is in [the probes](oracle/row_inputs.rs).
* K selects the first matching capability and filters work in source
  order. The filter uses two named predicates, a local 128-slot table
  for up to 64 keys, linear search for larger sets and a membership
  loan across pages longer than a binding slice. Rust projects work
  tickets and retains the original typed payloads. K decides how to
  handle the delivery verdict and writes refusal details.
* K builds the ordered close findings in one operation. Each row has
  message and loss spans and a severity. The Rust caller retries a
  short buffer and converts the completed rows to Diagnostic values.
* [Policy](policy.lsrk) decides admissible delivery verdicts, released
  work membership, source boundaries, selection on a host, whether an
  input ran, refusal classes, close flags, failed test counts and handle
  fallback for a missing result. Rust retains the lists and result slots.
* [Lifecycle](lifecycle.lsrk) sequences attachment, optional startup,
  readiness, failed-child reap, initial URL call, the undo fallback and
  host opening through checkpoint observation. A request borrows one
  client slot. The synchronous caller drops the client, child handle,
  errors and snapshots on return. The next step checks session, epoch,
  serial, resource, count, operation and status before consuming a reply.
* [Reporting](reporting.lsrk) writes the command conflicts, lost edits
  and warnings, settlement, reopen, handles, leases, requests and reply
  refusals into a caller loan. A short loan returns -1. The caller discards
  partial bytes, grows its buffer and retries before publication.

Rust still owns the public Request and Outcome and the `FnOnce` closures
in run, acted and the authored suite. It classifies the app and Contract
file, calls the driver, assembles rows and findings, maps named diagnostic
IDs and fixes, and allocates String, Vec and serde_json values. Rust
dispatches engine and host operations, chooses or resolves targets,
decodes typed answers, handles edits and undo, obtains the Wait plan,
reads inspection publications, routes why, and does the missed-handle
lookup. This overlay uses the Rust implementations of the sibling
commands in the table. The joined checks exercise the actual K interfaces
of the other groups separately. [Blockers](BLOCKERS.md) describes the
remaining boundaries and the observed failures.

## Reproduction

Use the port environment with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
K_PIN, EXACT3_PIN, RUST_TREE, RUSTUP_TOOLCHAIN and CARGO_TARGET_DIR.
Use a dedicated build directory. Cargo runs offline and locked. The test
driver stages the pinned CLI in two scratch workspaces in succession and
checks the test sources against the reference before running each.

| Command | Evidence |
|---|---|
| `./check.sh` | Reharvest the Rust vectors, verify and replay K, verify the mutation ledger, compare unmodified package tests, and check the recorded walks. Writes [evidence](evidence.json), [hourly hosts](hosts.json) and [the additional Notes actions](after.json). |
| `./check.sh quick` | Run 2,000 trials per category, the binding controls and fixed tests. Use `SES_CLI_LINK=1` for the extra scratch package build. |
| `./check.sh k-only` | Verify both targets and run all four K executions from the committed vectors without a Rust tree. |
| `./check.sh portable` | Add Rust differential generation, binding controls and mutation checks to the K replay. |
| `./check.sh joined` | Build and replay with five sibling groups from a full checkout using the lead assembler. Writes [joined results](joined.json). |
| `SES_CLI_WEB=1 ./check.sh` | Also run the web consumers of the Notes and Feed fixtures. Requires the cached browser and browser dependencies. |
| `./check.sh bench` | Alternate optimized Rust and K on the same captured clock walk. Print ten raw pairs with a Rust control and process peak memory, then write [bench.json](bench.json). |

The default exit status checks differential agreement. Inspect
`rung3_passed` separately. The unmodified package fails at the reference
pin. Those errors remain failures. Use `capture` only to regenerate
the private vectors, and `record` only to regenerate the two walk files
from an independent stock run. The ordinary check reads both frozen sets.
[The sweep](oracle/sweep.py) checks the compiler pin and source, test,
vector, vendor and ledger hashes. The four independent unchanged files
keep their original results. The clock and row ledgers live in
[batch-mutations.json](oracle/batch-mutations.json). Two equivalent
changes are reviewed against specific source hashes in
[equivalence.py](oracle/equivalence.py). The scalar-only legacy script
is retained for checking its recorded digest. Use the group check to
run current sweeps.

The harness and adapter are scaffolding. Count physical lines in
`oracle/*.{rs,py,js,lsrk}` and `oracle/adapter/*` separately. Exclude all
generated bindings, vendored code, data files and reproducers.
The harness has 1,839 lines and check.sh has 13. The adapter directory
has 571 lines, including 140 for binding controls and one digest line. None contributes to
the Rust coverage totals.
