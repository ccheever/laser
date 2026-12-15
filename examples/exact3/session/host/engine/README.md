# Session engine host

Interface plan for the pinned Rust crate. Coverage records delivered behavior.
The se_ prefix identifies this crate. There is one state per host. The host
executes filesystem, session-client, scene, diagnostics and callback requests.
K decides the next request, what to retain, when to publish and how to fail.

| Rust public item | K interface | Owner |
|---|---|---|
| Interim, Interim::launch | se_start, se_copy | K launch sequencing, host lends client and app resources |
| Host::about | se_about | K design selection, caller borrows host descriptor |
| Host::send, Host::send_journaled | se_act, se_journal, se_present | K dispatches records, commits journal and advances revisions. Host holds opaque foreign payloads |
| Host::replay_copy, CandidateStyle::replay_candidate | se_copy | K selects checks and restoration, host owns returned carrier |
| StagedStyle::staged_style | se_style, se_replay | K sequences candidate, cleanup, callback and live replay. Host executes each request |

Run ./check.sh with RUST_TREE pointing at the pin and the compiler and cache
environment set. ./check.sh bench compares admission of delivered replies on
identical verdict and checkpoint sequences, including the boundary call.
