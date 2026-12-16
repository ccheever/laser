# Forma commands and design server

This group owns the two binary modules and seven test paths in coverage.csv.
The interface below is the integration target. See NOTES.md and evidence.json
for the subset actually implemented. The pin's physical line counts follow
the lane brief (the assignment ledger included a final empty segment).

| Rust item | K interface | Owner and lifetime |
| --- | --- | --- |
| forma::run | cli_forma_run | Command lends UTF-8 arguments. K chooses the verb, flags, input and next operation before the first read. Command releases argument storage after dispatch. |
| forma::svgs | cli_forma_svgs | Admission owns sorted, distinct paths. Icon names borrow the pinned folding. |
| forma::admission | cli_forma_admission | One check owns its compiler session or temporary app and all cleanup. |
| forma::admission_with_overlay | cli_forma_admission_with_overlay | Check retains source and overlay until compile completes. Ordered diagnostics outlive the scratch app. |
| forma::design | cli_forma_design | Command owns resolved path and file requests. A missing default design stays absent. |
| forma_serve::PROTOCOL | CLI_PROTOCOL | Immutable protocol bytes. |
| forma_serve::run | cli_forma_serve_run | Server owns partial input, request sequence, client, lock, snapshots, outstanding journal and inverse FIFO. Host loans expire on every return. |
| forma_serve::digest | cli_digest | K hashes arbitrary bytes and writes 64 lowercase hex bytes into caller storage. No text conversion. |
| Server::known | cli_forma_known | Server retains a walk until the checker owns the inputs. Reject stale jobs by key. |
| Server::known_under | cli_forma_known_under | Server rechecks only a live key and otherwise reads the checker's failure cache. |

The group joins after forma_watch, forma_view and forma_emit in PLAN.md.
The protocol talks to producers through bounded requests. Server-owned
transactions must stage before publication, check each expected revision,
and distinguish withdrawal from recovery after the first rename. Undo
consumes its ID only after success. Drop retained graph, job and edit
leases on eviction or close. Cargo tests stay in the pinned Rust tree.

Run `RUST_TREE=/path/to/exact3 ./check.sh` with the lane toolchain,
cache and target variables. Use `./check.sh bench` for the paired sample.
