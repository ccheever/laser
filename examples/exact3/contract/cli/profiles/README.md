# Contract profiles

The profile group checks syntax before lowering. It borrows the syntax file,
manifest and resolved dependency results for one synchronous call. The caller
owns the source map, input lifetimes and backing loans. K owns traversal,
selection, diagnostic order, deduplication and the length it publishes.
A short loan requests more space and publishes nothing. A trap discards the
attempt. No pointer or mutable global survives a call.

| Rust entry | K interface | Owner and result |
|---|---|---|
| terminal::Admission::{Cell, Admit, Quantize} | CliAdmission in shared.lsrk, tags 0, 1, 2 | Read-only schema, absent ID for None |
| terminal::admission | cli_admission | K terminal column by style row |
| terminal::check | cli_terminal_check | K terminal tags and style refusals in source order |
| picker::handled | cli_handled | K ordered lowercase MIME and extension list |
| picker::check_manifest | cli_picker_check_manifest | K missing targets, share route and accept diagnostics |
| orientationlock::check_manifest | cli_check_manifest | K top-layer ancestry and manifest intersection |
| watch::admits | cli_watch_admits | K watch style column |
| watch::admits_prop | cli_watch_admits_prop | K watch property column |
| watch::check | cli_watch_check | K ordered distinct watch diagnostics |
| watch::compile_watch, re-exported as compile_watch | cli_compile_watch | K entry sequence without site capture |
| watch::compile_watch_with_sites | cli_compile_watch_with_sites | K load requests with capture passed through |
| watch::compile_loaded_watch | cli_compile_loaded_watch | K admission, root check and delegation to the compiler |

The graph and driver own loading, source resolution and plan creation.
Lowering owns attribute targets, style expansion and collection validation.
Snapshot owns leaf paint diagnostics. These interfaces supply completed inputs
until the groups join. The Rust harness and adapter are scaffolding.

Run `./check.sh` with RUST_TREE pointing to the pinned source archive and
the Laser and Cargo environment from PORTING.md. Use `./check.sh bench` for
paired warm terminal schema lookups over every style ID. Compare elapsed
nanoseconds per equal batch after checking the results and record memory
separately. This is a baseline with no shipping decision.
