# exact-loop defects

The contract below covers loop/src/defects.rs. The implementation and evidence
ledgers distinguish landed operations from the intended interface. The eight
census files remain Rust tests. They invoke the exported methods, the binary
and the real process helpers.

| Rust | K counterpart | State and publication |
|---|---|---|
| TABLE, PLATFORM_VARIABLE, PLATFORMS, QUALIFIED | lo_defects_literal, lo_defects_platform | K owns constant bytes and platform order. Caller owns the copied prefix. |
| Table.defect | LoDefectTable.defect | Invocation borrows an ordered list of LoDefect rows. |
| Defect.id, class, platform, unit, seed, expect, awaited | LoDefect.id, class_name, platform, unit, seed, expect, awaited | Text IDs span validated bytes. Missing awaited is 0xffffffff. |
| Defect::active | lo_defects_active | Pure presence check. |
| Defect::witness_prefix | lo_defects_prefix | Caller supplies capacity. K publishes the full prefix. |
| Defect::misshapen | lo_defects_misshapen | Pure check returns a static diagnostic ID. |
| shape | lo_defects_shape | K finds the first matching ID and seed owner and orders diagnostics. |
| Record.id, unit, seed, platform, status, witness, exit, revision, tree, output_sha256 | LoDefectRecord with exit_code for exit | Invocation retains check bytes, identity and result until publication. |
| WRAPPER_OVERHEAD, wrapper_run_allowance | LO_DEFECTS_OVERHEAD, lo_defects_allowance | K deduplicates active candidates and sums charged phases with the startup allowance. Dispatch supplies limits. |
| run | lo_defects_step, lo_defects_options, lo_defects_select, lo_defects_classify, lo_defects_judge, lo_defects_record | Invocation owns decisions, execution reuse by unit and platform, interruption, witness and publication. Host services lend OS results. |

Use `bash check.sh` with LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN,
RUST_TREE, LASER_CACHE_DIR and CARGO_TARGET_DIR set. Use `bash check.sh bench`
for paired timings. See NOTES.md for the projection and remaining host work.

## Current boundary

The production module is the concatenation in `order` after merging
imports like the parent driver. Stage the parent's types.lsrk and
shared/unit_catalog.lsrk. The base module uses the same unmodified
files as the lead. The group vendors text and digest from snapshot 007.
The check compares these files byte for byte and checks the debug
escape table against the selected rustc. K builds without a Rust tree.

K owns the TOML read through schema 9, active and awaited rules, Unicode
validation, ordered table findings, options, selection, candidate lookup,
deadline sums, phase order, interruption decisions, log tails, SHA-256,
witness selection, status, revision comparison, destination and JSONL
bytes. It requests temporary-file creation, write, publication and
cleanup. A refused write cannot publish. See NOTES.md for the lifetime
of a request and its borrowed tables.

Rust retains the generic serde traits on Table, Defect and Record for
external callers. The adapter supplies the typed projection, stores
the per-run backing buffers, converts output to serde_json::Value and
owns the OS handles. It drives synchronous callbacks for the signal
monitor, deadlines, guard setup, shell commands, measurements, Git
and temporary files. Units, timing, gate, process and artifacts service
bodies used by the adapter are the reference crate's. The production K
catalog lookup uses the shared catalog. A complete replacement still
needs the service integrations and generic data boundary.

## Evidence

Run from the group directory with `bash check.sh`. With the lane
environment, RUST_TREE defaults to its disposable Exact3 copy. Elsewhere
supply the pinned tree explicitly. Cargo runs offline and locked. The
first build can take several minutes. The driver creates a scratch
Git repository on main for the exported workspace, with one commit.
There is no historical ledger parent in this export. The Git fixture
tests supply their own parent and candidate branches.

The original 4 library cases and 50 integration cases run in stock,
capture and adapter builds. Capture adds two private boundary probes.
The driver compares all original test names and the workspace census
failure text, preserved in [the stock log](oracle/stock-failure.log).
A passing group check means differential agreement including that
failure. The named test still fails. Every test input reaches K in
the adapter run. The Rust census scanners stay Rust oracles.

The 513 lines of Rust capture, generators and benchmarks, and the 793
lines in oracle/adapter, are scaffolding. Generated bindings are
disposable. The harness also has 610 Python lines, 76 JavaScript lines
and 287 K test lines before generation. There is no dependent of exact-loop in the pinned workspace.
The CLI is exercised through the runner fixtures. No integrated rung is
claimed.
