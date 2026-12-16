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

## Views and release

The public schema queries take u32 row IDs. The group uses a private,
read-only preorder view of the syntax, manifest and completed lowering
results until the compiler groups join. It is supplied by the typed
producer in oracle/adapter/view.rs. Each row starts with its exclusive
byte end, an interned span ID, a one-byte kind and its payload length.
The three integers are little-endian u32. Children immediately follow
the payload. Text must be UTF-8. Kind 11 is a binary64 payload and kind
29 is a u32 ID. Bounds and payload encoding are checked in walk.lsrk.
The producer guarantees the typed child relationships. This view is
internal and has no general-purpose untrusted deserializer.

The caller supplies initialized loans. K chooses the traversal, scratch
offsets, diagnostics and publication length. An error row contains its
exclusive end, span ID, NUL-terminated ID and message bytes. The picker
uses a sequence of length-prefixed declarations and a separate route
workspace. No result borrows its workspace. The adapter retries a short
loan from the beginning and translates successful rows to CompileError.
No prefix is published on a negative return. The typed caller supplies
the default pass name and source map. K selects the diagnostic origin
with cli_watch_origin, including the root path for a component mismatch.

The syntax projection preserves action blocks, branches, match arms and
continuations. K decides which rows to visit. The watch helper
cli_watch_paths uses the paths group's raw Unix join to produce both
paths, including app.json. The watch sequence uses local operations 21
through 25 for reading, finding the app root, loading, checking and
compiling. Each response must repeat session, generation, sequence and
operation, followed by a status. Only a successful prefix can be extended.
The host releases call-local handles and partially built results on exit.
K computes the unqualified attribute offset in cli_watch_plain. Request
25 carries the capture tag (0 through 7), the app flag and the Web profile
tag in words 4 through 6. The Rust adapter executes the requested calls,
supplies lower and snapshot results, resolves graph spans on request and
holds the graph, plan and sites across requests. The trace oracle runs the
original driver functions against injected callback failures on both
loaded and unloaded paths. Cancellation is an additional protocol test.

## Reproduction

Use a Unix host with the pinned Rust toolchain, Node, Clang, Laser,
Lean and kmutate on PATH. The check uses the lead's
scratch-tree builder and compiler wrapper. It compares harvested vectors
byte for byte, then checks the native, sanitizer, Pilot and Wasm results.
The final stages run stock and adapted Cargo suites including
exact-agent-mcp. **A failed suite keeps the check red** even when the
same test fails in both runs. The local index, generated ABI, logs and
build outputs stay under CARGO_TARGET_DIR. Paths in evidence use WORK
for its profiles subdirectory and TREE for the scratch Rust checkout.

Build K alone by piping the output of `python3 -B oracle/join.py` to a
source file in scratch and running `$LASER build profiles.lsrk --release
--lean --emit-abi abi --static-lib libprofiles.a` there. No Rust input
generates constants or implementation code. Only whole declarations
needed from the vendored snapshots enter the join. The paths group
already defines cli_path_join and cli_policy_copy in the full compiler.

## Test fixtures

The original Rust tests stay intact. Each test also supplies inputs to K.
The control and wakelock fixture functions live under oracle and are
excluded from the production join. They cover the grammar, boot state,
control combinations and color spellings exercised by the assigned tests.
They do not implement a general runner, product parser or lowering pass.

* The control replay compares the complete ordered warning IDs and messages
  for all 28 app constructions. It reads syntax and line tables, host names
  and the original design text. K resolves class branches, inheritance and
  overrides, groups the unsupported controls and computes label contrast.
  The ratio and power functions come from Forma and base/libm.
* The wakelock replay checks each prop at boot against the original runner
  assertions and compares full IDs and messages for rejected values and
  scripts. It reads the valid holder steps and their lines. A separate K
  replay writes the full JSON from the stock parser's projection.
* The orientation replay supplies all four cases to the manifest check.
  A separate private test checks two distinct locks sharing one span.
  The driver trace oracle captures callback order and injects one failure
  at a time into the original watch compilation functions.

The check compares committed vectors before the mutation stage. The audit
uses one worker with the default kmutate sample on each production file.
A SHA-256 digest covers the staged dependencies, production file and
replay tests with their separate lengths. An identical input retains the
recorded mutation result and its original compiler pin. New guard cases
run with the vectors. For edits found before a new guard
was added, confirm.py replays the changed functions and callers alongside
the unmodified version. A witness requires the control to pass and all
three arms to report false or the same bounds trap on the mutant.
Equivalent changes are listed in mutation-survivors.tsv.

## Accounting

The eight production files contain 899 lines of K. The following counts
are excluded from port work.

| Scaffolding | Lines |
|---|---:|
| Rust adapter | 585 |
| Rust oracle | 1,052 |
| Python harness | 1,310 |
| K fixtures and tests | 576 |
| JavaScript Wasm replay | 61 |
| Vendored Rust projection packer | 1,162 |
| Vendored K test dependencies | 2,794 |
| Vendored K production dependencies | 4,730 |

The profile tab-separated inputs store hex payloads with a dash for a
zero-length answer. An empty field within a row is an empty input.
