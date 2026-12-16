# Exact CLI in Laser K

Experimental. Keep shipping Rust in place. The [plan](PLAN.md) defines
ownership and the [ledger](coverage.csv) distinguishes working code from
the target API below. See the [lane report](REPORT.md) for the integration results. [Groups](GROUPS.tsv) includes every source and test
at the pin. This crate has no Cargo reverse dependency. The session
verifier invokes the real binary in its cli integration suite.

## Public API and ownership

All K names in the table have the xcli_ prefix except records and
constants. Nested modules under private ops are integration boundaries.
Fields follow [shared.lsrk](shared.lsrk). Foreign Request, Outcome,
Envelope, Diagnostic and Id retain the op and diag layouts.

| Rust public path | K counterpart | Sole owner |
|---|---|---|
| VERSION, grammar, operation | build metadata, XCLI_GRAMMAR, xcli_operation | Catalog publishes immutable data and borrows rows by offset |
| table::{HOSTS, GLOBAL_FLAGS, GLOBAL_REFUSALS, BUDGET, OPERATIONS} | XcliGrammar.hosts, global_flags, global_refusals, budget, ops | Catalog freezes the ordered lists and dispatch ordinals |
| spec::{Budget, FlagSpec, ArgSpec, TargetSpec, OpSpec} | XcliBudget, XcliFlag, XcliArg, XcliTarget, XcliOp | Grammar holds texts and optional XcliBounds |
| spec::ArgKind::{String, Path, Integer}, word | XcliArg.kind, word family 0 | Spec maps zero-based tags to immutable bytes |
| spec::SideEffect::{WritesFiles, Network, Spawns, Device}, word | XcliOp.effects, word family 1 | Spec owns names |
| spec::Progress::{None, Events}, word | XcliOp.progress, word family 2 | Spec owns names |
| spec::Cancellation::{Instant, PerFile}, word | XcliOp.cancellation, word family 3 | Spec owns names |
| spec::OpSpec::{writes, usage} | writes, usage | Spec borrows one row and owns output cursor |
| help::{top, verb, parser_refusals, total_bytes} | top, verb, parser_refusals, total_bytes | Manual controls spacing, order and byte count |
| reference::page | page | Manual owns links, sections and JSON formatting workspace |
| schema::{input, output} | input, output | Catalog owns definitions, property maps and merged schema |
| parse::{Grammar, CommandLine, COMMAND} | XcliGrammar, XcliLine, XCLI_COMMAND | Grammar lends rows, line owns argv, starts and command text |
| parse::CommandLine::{new, token, span, end, without, with} | line, span, edit_line | Line owns byte ranges and replacement argv |
| parse::{refusal, help_fix, nearest, unknown_verb, parse} | refusal, help_fix, nearest, unknown_verb, parse | Parser owns edit distance, flags, args, request or ordered diagnostics |
| ops::{target_at, session_unavailable} | target_at, session_unavailable | Parser selects the last target and produces a typed non-Unix refusal |
| build_why::{revision, why} | revision, why | Release owns pin selection and build or session routing |
| run, run_os, main | xcli_os_args, xcli_invoke, xcli_receipt_input, xcli_finish | Process owns decoded arguments, clock, dispatch and receipt |
| public_location, internal, panic_record | public_location, internal, panic_record | Process owns path masking and diagnostic construction, host supplies panic payload |
| build_signing_unavailable | signing_unavailable | Release owns host diagnostic |
| output_failed, emit, render::envelope | output_failed, emit, render | Process owns stream, rendering, retry and exit. Host writes and flushes |
| binary main, dev_preflight::main, session::main, static_web::main, tui::main | entry, dev_preflight, session, static_web, tui | Launch owns child and installed part lifetimes |
| ops::{help, version, operations, explain}::run, operations::row | help, version, operations, explain, row | Catalog owns projections and verb lookup |
| ops::{check, fmt, module}::run | check, fmt, module | Admission owns overlays, target validation and edits |
| ops::{fix, dev, feedback}::run | fix, dev, feedback | Separate file, preview and consent lifetimes in PLAN.md |
| ops::release::{setup, signing_unavailable, build, push, symbolicate, migrate}, update::run, verify::{verify, wait} | setup, signing_unavailable, build, push, symbolicate, migrate, update, verify, wait | Release owns staging, waits, cancellation and cleanup |

## Reproduction

Run `./check.sh build` with LASER, LASER_LEAN_CHECK and LASER_CACHE_DIR
to compile every group together for native and wasm32 with Lean.
The build uses vendored inputs and temporary output. It needs no Rust
tree or Cargo and runs no tests. Node reads the Wasm export table
without instantiating the module. The build prints both verification counts
without refreshing any evidence.

For the full comparison use the pinned LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
RUSTUP_TOOLCHAIN, K_PIN, EXACT3_PIN and RUST_TREE. Use offline Cargo.
The entry points are ./check.sh and ./check.sh bench. Only executed
checks in evidence.json count. Test harness and adapter code are
scaffolding and receive no port credit.

The [dev interface](dev/README.md) lists the owners of the terminal,
watch, preview server, command and device selection state. Run python3 -B oracle/coverage.py to
refresh the ledger from group sheets after a merge. This also uses
the joined test outcomes recorded in evidence.json. Group-only runs
cannot confirm cases that exercise more than one handler.

Run ./check.sh join for the shared declarations and both target
builds. [Current target evidence](joined-targets.json) contains the
source list, commands and verification counts. The separate
joined.json stores the last full group sweep at its own compiler pin.
Run ./check.sh k for the group replays and ./check.sh all for the
complete differential run and unmodified Cargo suites.

## Implemented sections

The [feedback group](feedback/README.md) owns the session ledger, audit,
configuration, redaction, payload construction, consent policy,
submission, receipt updates and host operation order. The Rust host
retains OS handles and projects typed values. See the group study
for the Contract parser dependency and remaining conversion costs.

The [launch group](launch/README.md) controls startup, sibling tools, static web
and the resident session. Launch adapters live in the scratch binary. The
library lends the same generated bindings to both entry points.

The [process group](process/README.md) owns terminal envelope rendering,
including the receipt input and diagnostic tree. K also constructs the panic and stream failure records. K controls printing through flush and failure. K now schedules invocation and projects the receipt, verdict and next commands. Rust lends handles and constructs the public types.

The lead ports spec.rs, help.rs and reference.rs in manual/, and
parse.rs and ops/mod.rs in [parse/](parse/README.md). [Catalog](catalog/README.md) covers version, help, operation listing, both schemas, diagnostic explanation and table generation.
[Fix](fix/README.md) projects decided items into rows, counts, artifacts,
JSON, text, next commands and findings. K bounds the records input, selects findings and producer arguments, decodes typed arrays, normalizes alternate forms, reports field errors,
orders nested edits, groups aliases, checks metadata and plans edits.
K controls sibling creation,
write progress, the final revision check and cleanup. [Admission](admission/README.md)
owns formatter decisions, diagnostic ranges, atomic file effects,
check input selection, bounded reads, the editor buffer decoder,
admission guidance, host finding order, module creation and inspection.
It also projects compiler diagnostic messages, ranges and typed holes
and constructs the final check result. [Release](release/README.md)
validates replay commands and constructs the next commands for
verification and wait results. K also chooses the toolchain operation,
trust anchor, update refusals and stale-head warning. K selects Unix
revisions and routes and renders build explanations. K requests host
facts and constructs setup results and signing guidance. Push uses
K to validate profiles, order reads and check both types of receipt.
K requests the fault and archive in sequence, checks both digests,
resolves sites with Delivery and builds each frame or refusal.
K orders the migration walk and composes the stability inventory,
platform policy and checklist. Contract provides the workspace
and source migration calls.
Contract still supplies the actual formatting pass. Rust supplies
dispatch, OS access and the unported handlers. The manual
group does not claim the entire
table.rs suite. It also tests host admission, fixtures and handlers
owned by other groups. The caller supplies valid typed OpSpec fields,
including UTF-8 str inputs. The packed offsets are a private ABI and
must never come from unchecked user input. manual/grammar.lsrk is the
immutable table loan. check.sh compares it with the Rust projection.
The six exact copies under vendor/base/ are from snapshot 006.

The two render passes measure and write. A count larger than capacity
leaves the result private. Discard the whole output on a trap. The
reference writer also borrows a u32 tape and a separate JSON buffer.
It returns −1 for short scratch and −2 for invalid JSON. The adapter
interns K word bytes to preserve Rust's static lifetime, supplies storage
and projects typed arguments. It contains no fallback formatter.

The parser uses the same immutable grammar loan. It selects the
operation, parses each argument and emits a request, ordered diagnostics
or a file check. Rust materializes the foreign Rust types, supplies a
current directory and returns the Boolean result of each requested
stat. Commands and diagnostics are computed by K at runtime. Six
unchanged diag files in parse/vendor/diag supply the range implementation.

* Run `./check.sh join` to test the 13 frozen and 21 additional records and build the
  landed groups together for native and Wasm. [PLAN.md](PLAN.md) specifies
  the order, provider imports and one shared record file.
* Run `./check.sh k` for the committed K and vectors without a Rust tree.
* Run `./check.sh` with RUST_TREE at the pin to compare fresh and stored
  vectors, check Lean, run three-arm replay and Wasm, probe skipped
  adapter calls, compare one million generated rows and one million
  generated command lines, and run both stock
  and integrated suites. The driver compares every named outcome and
  checks that the test files still match the pin. Test workspaces
  and full logs are under CARGO_TARGET_DIR/xcli. A failing Rust suite
  makes the command fail even if stock and adapter agree. See
  [joined.json](joined.json), [manual and integration evidence](evidence.json),
  [parser evidence](parse/evidence.json), [catalog evidence](catalog/evidence.json)
  [fix evidence](fix/evidence.json), [admission evidence](admission/evidence.json)
  [release evidence](release/evidence.json) and the
  [update comparison](release/update-comparison.json) and the
  [build explanation comparison](release/why-comparison.json) and the
  [host setup comparison](release/setup-comparison.json) and
  [push study](release/push-comparison.json) and
  [symbolication study](release/symbols-comparison.json) and
  [migration study](release/migration-comparison.json).
* Run `./check.sh bench` for matched samples. [Research](research.md)
  explains the controls and performance regression against tuned Rust.
* When K or its vectors change, use
  `kmutate manual/help.lsrk --root . --fast './check.sh core' --run './check.sh replay' --max 40 --jobs 2`.
  Use core also for spec and grammar, words for words and replay for reference.
  [Equivalent survivors](mutation-survivors.tsv) are listed separately.

The following counts include the harness, benchmarks and integration
drivers under each oracle directory. The adapter column counts handwritten
Rust in its adapter subdirectory, including probes.

| Directory | Harness lines | Adapter lines |
|---|---:|---:|
| Root | 1,944 | 319 |
| parse | 1,495 | 352 |
| catalog | 2,223 | 352 |
| fix | 4,244 | 1,256 |
| admission | 6,379 | 1,552 |
| release | 7,482 | 2,134 |
| process | 1,774 | 733 |
| launch | 1,329 | 543 |
| feedback | 6,030 | 2,853 |
| dev | 4,528 | 2,117 |
| Shared tests and driver | 1,190 | 0 |

The module
schema provider supplies another 313 lines of borrowed adapter code.
The delivery provider supplies 78 lines for the typed site loan.
The Apple device provider supplies four unchanged Rust fragments
totaling 435 lines before selection in the temporary join.
These counts exclude generated bindings and
vectors. None of this scaffolding earns source credit.
