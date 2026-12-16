# Session commands

This directory covers the commands row in [PLAN](../PLAN.md). The table
gives the target interface. [Coverage](coverage.csv) records actual evidence.
The request supplies borrowed arguments. Command state is per invocation.
No transient borrow may survive a client call. The resident alone owns the
checkpoint. A pre-attachment refusal has none, a later refusal uses the
last observed one. The caller releases the client on either return path.

| Rust in session/src/cli.rs | K counterpart | Owner and lifetime |
|---|---|---|
| authored_test | ses_cli_authored_test | Command owns suite ordering, test names, rows and findings. Driver owns each temporary app. |
| open | ses_cli_open | Request chooses engine or named handle before launch. |
| press, type_text, back | ses_cli_input | Command resolves a node where needed and observes one input through settlement. |
| scroll | ses_cli_scroll | Request decodes motion and reads the last turn's position. |
| clock | ses_cli_clock | Request decodes a bounded seek or settle. |
| clock_time | ses_cli_clock_time | One accumulator per read of borrowed ordered turns. |
| show | ses_cli_show | Command holds texts and optional selection until publication. |
| requests | ses_cli_requests | Command borrows work in release order and appends engine calls. |
| answer | ses_cli_answer | Command chooses body or failure and selects the first matching capability. |
| wait | ses_cli_wait | Request owns option choice. Waits owns compiled state and evaluation. |
| inspect | ses_cli_inspect | Command checks the inspected range against a leased source. Inspect owns lookup and provenance. |
| set_token | ses_cli_set_token | Command owns dial validation and diff presentation. |
| set_style | ses_cli_set_style | Command selects set or remove. Host or resident applies the edit. |
| undo | ses_cli_undo | Command selects the host and requires a place and inverse. |
| reopen | ses_cli_reopen | Command publishes URL and optional text verification after acceptance. |
| style | ses_style_read | Inspect owns the read through publication. |
| close | ses_cli_close | Command aggregates closed hosts and ordered findings. |
| not_saved | ses_cli_not_saved | Command splits counts and writes losses and warnings in order. |
| turns_recorded | ses_cli_turns_recorded | Request chooses last, since or at. Record stays borrowed. |
| why | ses_cli_why | Request routes a property to inspect or reads the journal. |
| leases | ses_cli_leases | Request reads the machine registry without reclaiming a lease. |
| verify | ses_cli_verify | Request owns wait budget and missed-handle fallback. |
| handles | ses_cli_handles | Command borrows ordered handle rows for display. |
| open_host | ses_cli_open_host | Worker owns before/after tickets and publishes a single checkpoint. |
| lookup, provenance, select, deselect | ses_lookup, ses_provenance, ses_select, ses_deselect | Re-exports owned by inspect. |
| checkpoint, studio | ses_inspect_checkpoint, ses_inspect_studio | Inspect owns the Studio projection. |

The five test paths stay Rust. Helpers supply the proxy, app copies,
walks and envelope checks. They have no independent command implementation.

Run `./check.sh` with the port environment and RUST_TREE pointing at the
pinned workspace. The benchmark workload is the captured clock walk,
comparing alternating optimized pairs and a second Rust control on the
same prebuilt turns, including projection cost. Record raw nanoseconds
and transient heap bytes. No performance gate.
