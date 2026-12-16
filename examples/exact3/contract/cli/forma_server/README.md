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

## Progress

The wire, protocol, journal and recovery modules cover the reader,
SHA-256, dispatch through the method boundary, journal validation and
recovery. The Rust observers include the private methods verbatim in
scratch. For recovery the harness redirects the three filesystem
operations to a trace recorder. It checks every read, sync, rename,
removal, failure and withdrawal in order. Decoding reuses the paths
group's JSON reader and the Forma view group's temporary name parser.
The host supplies raw operation results. The journal and snapshot
digests are produced in K.

Dispatch replay of a case checks which method runs and when the reply
requires presentation. The method result and the final reply still
need their own checks. Test rows stay untouched until then.

The options and design modules check every observed argument list
plus independent argument combinations, standalone design paths,
mode parsing, profile diagnostics, formatting and IR choices. The
commit module sequences publication, pre-rename conflict checks,
withdrawal, recovery and final synchronization. The differential
harness replaces the scratch commit method's file host with a recorder
and turns test exits into observed results. It retains the original
ordering and checks the session counter after each run.

Startup checks canonical roots, rejects invalid relative designs,
acquires the file lock, verifies the held identity, recovers and
sweeps only after synchronizing the state directory. History keeps
the client named by hello, the session counter and the tickets of
the last 256 issued inverses. Failed undos retain their tickets.
The startup oracle supplies scripted metadata and file completions
around the Rust control flow. History compares issuance and removal
against the pinned server's map and queue.

The snapshot module checks the preconditions of a write or undo,
preserving repeated stale names across the two precondition lists.
It also orders regular sibling files and checks every distinct byte
payload written by the test observer. Retention uses interned complete
keys for build and candidate leases. The transaction owner controls
the order of parser, package, plan, commit, event and undo requests.
The Rust harness supplies provider results, with distinct traces for
write failures, empty changes, undo and an unconditional token edit.

K selects the read providers, distinguishes motion sites from plan
sites and applies the export baseline policy. For all 292 nonempty
replies the response comparison takes field loans from Rust and
checks the entire framed result, including a changed event after
the reply. View, edit and scrub answers stay opaque at this boundary.
One crash test has no response. The reply Wasm build joins the same
imports in scratch to request a 512 KiB stack for the large export.
Admission uses fresh compile sessions or a temporary app, controls
which SVGs are copied, and partitions compiler failures by file.

The frontend sequences design lookup, fallback text, parameterized
and package folds, profile-only failures, ancestor selection and the
last output operation. Messages formats diagnostic fragments, usage,
counts, temporary names and session timestamps. Publication writes
the canonical journal and chooses parent directory sync order.
