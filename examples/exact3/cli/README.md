# Exact CLI in Laser K

Experimental. Keep shipping Rust in place. The [plan](PLAN.md) defines
ownership and the [ledger](coverage.csv) distinguishes working code from
the target API below. [Groups](GROUPS.tsv) includes every source and test
at the pin. This crate has no Cargo reverse dependency. The session
verifier invokes the real binary in its cli integration suite.

## Public API and ownership

All K names in the table have the xcli_ prefix except records and
constants. Nested modules under private ops are integration boundaries.
Fields follow [shared.lsrk](shared.lsrk). Foreign Request, Outcome,
Envelope, Diagnostic and Id retain the op and diag layouts.

| Rust public path | K counterpart | Sole owner |
|---|---|---|
| VERSION, grammar, operation | XCLI_VERSION, grammar, operation | Catalog publishes immutable data and borrows rows by offset |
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
| parse::CommandLine::{new, token, span, end, without, with} | line, token, span, end, without, with | Line owns byte ranges and replacement argv |
| parse::{refusal, help_fix, nearest, unknown_verb, parse} | refusal, help_fix, nearest, unknown_verb, parse | Parser owns edit distance, flags, args, request or ordered diagnostics |
| build_why::{revision, why} | revision, why | Release owns pin selection and build or session routing |
| run, run_os, main | run, run_os, main | Process owns decoded arguments, clock, dispatch and receipt |
| public_location, internal, panic_record | public_location, internal, panic_record | Process owns path masking and diagnostic construction, host supplies panic payload |
| build_signing_unavailable | signing_unavailable | Release owns host diagnostic |
| output_failed, emit, render::envelope | output_failed, emit, render | Process owns stream, rendering, retry and exit. Host writes and flushes |
| binary main, dev_preflight::main, session::main, static_web::main, tui::main | entry, dev_preflight, session, static_web, tui | Launch owns child and installed part lifetimes |
| ops::{help, version, operations, explain}::run, operations::row | help, version, operations, explain, row | Catalog owns projections and verb lookup |
| ops::{check, fmt, module}::run | check, fmt, module | Admission owns overlays, target validation and edits |
| ops::{fix, dev, feedback}::run | fix, dev, feedback | Separate file, preview and consent lifetimes in PLAN.md |
| ops::release::{setup, signing_unavailable, build, push, symbolicate, migrate}, update::run, verify::{verify, wait} | setup, signing_unavailable, build, push, symbolicate, migrate, update, verify, wait | Release owns staging, waits, cancellation and cleanup |

## Reproduction

Use the pinned LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
RUSTUP_TOOLCHAIN, K_PIN, EXACT3_PIN and RUST_TREE. Use offline Cargo.
The entry points are ./check.sh and ./check.sh bench. Only executed
checks in evidence.json count. Test harness and adapter code are
scaffolding and receive no port credit.
