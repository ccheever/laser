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

## Current ownership

K parses arguments, including delegation before help, and chooses the
mode pins, path kind, fold, format decision, admission route and SVG
order. The presentation module makes component-ordered Unix path
keys, classifies trailing separators, filters parameter tokens, formats
evaluation lines and selects IR sections. The diagnostics module
matches profile lines, selects design errors and prints counts. A
separate static library uses exact-forma's K grammar and formatter for
local designs. The server frames input, validates UTF-8 and JSON for dispatch,
hashes bytes and chooses retention reuse. CliFsHistory owns the hello
client, name prefix, counter and ordered receipt directory. It searches
by serial after validating the session and the exact decimal spelling.
Each live receipt stores its files, digests, restore operands and line
bytes in typed K arenas. K chooses which slot to allocate or retire.
A failed undo leaves the original receipt live until a successful write.
K
computes stale file lists, journal bytes, commit steps and recovery
decisions. All public names in the table have an experimental entry.
`cli_forma_known` selects retention using the external checker's answer.
`cli_forma_serve_run` is the streaming part of run. The names alone do
not imply full method ownership.

The adapter still runs the original loader, folding, compilation,
IR serialization, worker, read and edit providers. It stores the Value tree,
snapshots, temporary editor projections and file handles. It still formats error messages and
replies and reads existing journal JSON. In particular, an accepted test
through this adapter does not prove that the Rust modules can be deleted.
The public CLI is a binary. The dependent exercises the library, with no
claim that its tests drive this binary.

`check.sh build` stages the K libraries, using the copied emitter
helpers and unmodified base snapshot. `check.sh unit` adds the differential
and bypass checks. The default also runs the stock and adapted suites and
audits the K sources. It preserves failures from the unmodified suite
and compares by name after retrying missing tests. An unchanged failure
set still leaves rung 3 open. The Rust overlays and generated bindings
live in the scratch target. The private-reader and digest functions are
extracted verbatim only for the oracle. K requires no Rust source to build.

## Size and evidence

The ten K implementation files total 956 lines. The adapter has 576
lines under oracle/adapter, including staging code. The other oracle
sources have 2,690 lines, including private checks and harness scripts.
Counts exclude copied libraries, generated bindings, vectors and evidence.

All seven Rust test files have native K replays of every case. The
original Cargo suites have six library-only cases. oracle/direct.py
additionally runs the unchanged direct base test with a K grammar from
exact-forma. The adapter decodes the returned syntax records. The
Rust checker consumes that design, including the axes and token rows.
The two timing tests run separately using the unchanged chain index
and reachability implementation from contract-lower. The adapter lends
token IDs to K and calls Rust with each selected chain. Three direct
import tests pass each K-parsed starting design to the original
importer. After applying edits the harness compares the K
parse of the resulting text with the original Rust parse. The
differential suite runs under optimized native, sanitizers, Pilot and
Wasm. It covers the K-owned sections of both source files. The seven
complete test-file replays use only the native library, so this ledger
keeps those test rows at rung 1.

A clean run compares the full stock and adapted failure sets by name.
A match passes the regression check. See evidence.json for the separate
integration result and oracle/interruptions.json for earlier failed runs.
Use `./check.sh collect` to repeat the K checks and read the already
recorded Cargo results in the same scratch directory. Each sweep has
a digest over its inputs and the compiler pin. The follow-up digest
also covers the added boundary cases, script, tables and equivalence
ledger. Unchanged sweeps can be reused.

The generated section checks use seed 0x17355aa0 for the server,
0xbad1731 for CLI operations and 173 for Forma syntax and formatting.
The commands python3 -B oracle/path_bench.py and python3 -B
oracle/history_bench.py use the last build's staged Rust and K inputs.
Full runs use one million comparisons per reported operation. See the
generated counts and the per-binding default and right-answer controls
in evidence.json. oracle/callers.sha256 pins the staged Rust callers.
Changing them requires auditing the use of each call result. The
controls do not establish ownership of the remaining Rust code.
See BLOCKERS.md for the scope limits of these measurements.

The imported emitter arguments file has a final blank line. It stays
byte-identical to the source, including that git diff --check finding.
