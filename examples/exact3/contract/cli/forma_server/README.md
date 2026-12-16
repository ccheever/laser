# Forma CLI and server

This group owns the standalone Forma command and its single-writer
server. The port is in progress. The test corpus is harvested.
Harvest alone does not count as K replay.

| Rust | K owner | Boundary |
|---|---|---|
| forma.rs | cli_forma_run | Keeps argv, mode, path and output choices. The file host returns bytes or an error. The Forma evaluator and the package walker borrow a design until completion. |
| forma_serve.rs | cli_forma_serve_run | One session owns the lock, session counter, journal, pending writes, unchanged snapshot, retained walk and up to 256 inverses. The host executes requested directory and file operations, returns identity and sync results, and carries wire bytes. |
| forma_serve.rs | cli_forma_line and cli_forma_digest | Keep bounded input between reads, discard through newline on overflow, validate complete UTF-8 before parsing and hash original file bytes. |
| tests/it/forma_cli.rs and six server files | oracle/collect.py | The observer retains the original test functions and assertions. It links the pinned crates and runs the pinned contract binary. Each case runs in its own process. |

The journal remains the authority until each rename and parent sync
has completed. A request borrows its snapshot for planning. Operations
publish only after the commit decision. The owner releases its lock
and worker on shutdown. Server tests that kill the child use the same
executable as normal requests.

The observer compares fixture writes, argument lists, CLI results,
protocol requests, replies and events against oracle/observed.tsv.
Its digests normalize the scratch root and process IDs and assign each
session a stable number in encounter order. Inverse counters remain
significant. The unmodified Rust calls use the live values.
