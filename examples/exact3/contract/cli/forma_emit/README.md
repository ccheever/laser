# Forma conversion

Interface contract for the binary modules at the Exact3 pin in [PLAN.md](../PLAN.md).
This is the target interface. See [coverage.csv](coverage.csv) for implemented subsets.
A writer borrows input synchronously and owns its cursor through publication.
The caller supplies disjoint initialized loans and releases them after consuming
the successful prefix. A negative i64 publishes nothing (-1 short, -2 malformed,
-3 overflow). The walk also uses -4 for a short state loan and -5
for a short directory loan. Paths are OS bytes. Token and JSON text is UTF-8. A command owns
argument and request order, cleanup, cancellation and final status. The host
executes file requests, holds handles and returns completions. Forma owns the
design, evaluator, vocabulary and import results for the duration of a call.

| Rust module and item | K entry | State owned in this group |
|---|---|---|
| forma_export::run | cli_forma_export_run | options and baseline before output |
| forma_export::export | cli_export | check then DTCG dispatch |
| forma_export::baselines | cli_baselines | adjacent directory path |
| forma_export::keep | cli_keep | validation, replacement sequence and eviction |
| forma_export::kept | cli_kept | newest first order and read budget |
| forma_gen::camel | cli_camel | word boundaries and case expansion |
| forma_gen::screaming | cli_screaming | word and intra-word breaks |
| forma_gen::typescript | cli_forma_gen_typescript | ordered unions, tuples and properties |
| forma_gen::css | cli_css | selectors and custom properties |
| forma_gen::rust | cli_forma_gen_rust | imports and constants |
| forma_gen::swift | cli_swift | member names and keyword escapes |
| forma_gen::kotlin | cli_kotlin | objects and constants |
| forma_gen::admitted | cli_admitted | invalid bindings and collision order |
| forma_gen::run | cli_forma_gen_run | options, app selection and changed files |
| forma_import::marks_only (crate) | cli_forma_marks_only | eligibility for shared planning |
| forma_import::plan_alone | cli_plan_alone | isolated request and reply |
| forma_import::run | cli_forma_import_run | file discovery and import options |
| forma_import::plan | cli_plan | request, baseline and diagnostic selection |
| forma_import::op_json | cli_op_json | operation fields and wire encoding |
| forma_import_css::run | cli_forma_import_css_run | cascade, markers, retries and write decision |

The golden Rust fixture also exposes BRAND, SURFACE_CARD and CANVAS_TEXT.
These are outputs of cli_forma_gen_rust, with no separate state.

## Implemented boundary

All four run entries parse argv. The returned IDs point into a borrowed
argument list. Status 0 publishes four IDs, with 0xffffffff for absent
flags. Status 1 requests help and 2 requests usage. No command holds a
loan across an effect. Rust still runs the surrounding commands, prints diagnostics and performs file calls. cli_export and cli_plan_alone are future entries.

| Input from the host | K result | Still in Rust |
|---|---|---|
| Checked names, export lines, host tags, fallback pairs, axes and outside values | Export visibility, colour choice, five file bodies and ordered binding errors | Checking, folded-value and vocabulary providers, non-colour conversion, app loader, path observations and writes |
| Completed app parameter table, path observations | Generation design and read fallback | params_of, root discovery, compilation and I/O |
| Design path, digest, regular entries with times, budget | Adjacent directory, validated filename, newest-first IDs, replacement requests, pinned eviction and next budget | DTCG, digest extraction, metadata and file calls, directory checks and read loop |
| Request tags, kind, prefix and borrowed operation fields | Marks eligibility, header and prefix diagnostics, directory stack, source rows and sorting, operation JSON | Value decoding, directory I/O, baseline recognition, plan execution, isolated dispatch and enclosing response |
| Raw stylesheet, prior source and selected tokens | Parsing, ranked declarations, tokens, refusals, removed block and rendered block with line number | Marker path, compiler recheck and writes |
| App parameters, candidate overlay and diagnostic fields | Shared session request 34, context entry and completion, producer selection, diagnostic publication, removal, unmarking and retry | Evaluation, compilation, compiler cache backing, file and line attribution, actual overlay text and command loop |

The ordinary private packet starts with a little-endian u32 field count and two
operation words, followed by absolute u32 field ends, then the concatenated
bytes. See oracle/adapter for the individual shapes. K validates the spans
and text. Baseline entries instead use a biased 96-bit timestamp followed
by the original OS name. Writers can touch scratch before reporting failure.
Only successful prefixes are consumed. Admission owns its temporary byte
and end-offset arenas, and the CSS reader owns the compacted text and winner table.
Generation lookup takes two request words and ten words per app.
The CSS request takes one app row, a file bit and four control bytes.
Four zero bytes request a call. The six-byte response contains the
producer (O or I), stage 11, operation 34, sequence, design source ID
and cache ID. Echo stage, operation, sequence and producer in that
order with the same app row and file bit. Stage 12 followed by three
zeros carries an evaluator refusal before compilation. A completion
adds a field packet with token and diagnostic rows. The group never retains
a host pointer between calls. See NOTES.md for the missing producers.
The generated native binding and the Unix adapter are trial scaffolding.

## Reproduction

In the lane, source the environment and set `RUST_TREE="$LANE_ROOT/rust"`. Elsewhere set
LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, RUST_TREE,
LASER_PIN (or K_PIN) and EXACT3_PIN, with the pinned Rust toolchain and offline Cargo
dependencies. Use a dedicated target directory. Its parent holds the
disposable emit-tree workspace and logs.

- `./check.sh` builds native and Wasm with Lean, compares the reference
  sweeps and replays, seeds faults, runs the stock suite, checks fresh
  Rust captures against committed vectors, then runs the same suite over K.
  It writes evidence.json. After an aborted it runner it inventories
  the original binary and reruns unreported cases by name. It requires
  matching test inventories, no additional failures, aborts or ignored
  tests, passing conversion and dependent groups, and selective bypass
  checks. A matching failure remains in the evidence.
- `./check.sh strict` also requires both Cargo suites to exit cleanly.
  Only a green integrated result could support rung 3.
- `./check.sh local` runs the above through the seeded faults, saving
  local.json under the target's forma_emit directory. `./check.sh replay`
  needs only committed K and vectors. No Rust source generates the K.
- `./oracle/audit.sh` samples additional faults in each implementation
  file. It reports surviving changes even for equivalent programs listed
  in mutation-survivors.tsv.
- `./check.sh bench` prints paired optimized timings, output capacities
  and bootstrap intervals for names, CSS cascade, CSS retry, directory import and large source bodies. `python3 oracle/bench.py` summarizes samples.txt.

The imports file precedes the fragments listed in order. The base 007
snapshot, Forma core name and Lower source files are copied unchanged
under vendor alongside the Forma export spelling and CSS parser. oracle/deps.py stages reachable definitions
and the lead's shared K files from the sibling CLI directory in scratch.
The source staging helper uses sources.lsrk for the entry selector.
The walk takes a six-word header (operation, path ID, directory bit,
pending depth, file count and byte count), two end offsets per file,
a directory ID loan and a byte loan. Retry short loans with the same
event. On completion send the indicated byte prefix to cli_fe_sources
for inline rows. Fields above 64 KiB use cli_fe_part and a String loan.
cli_fe_order requests byte windows of the selected keys and directs
the merge. Baseline directory pages use the same operation with the
reverse order and cli_fe_prune for global eviction after merging.
The host keeps path and string backing, page buffers and IDs.
The session staging helper loads the session and paths groups. Keep
those siblings in a sparse checkout. The adapter applies only to the
disposable workspace. Its library bridge passes the selected source
and a borrowed cache into the private compiler. It bypasses the Rust
CompileSession on the CSS overlay path.
The reference capture compiles private CLI modules there with test
functions appended. The CLI tests themselves stay unchanged.

## Checking the boundary

The oracle captures the private generation, export, Op, CSS and plan
interfaces plus both generation fixtures that call contract types.
The last two use the sibling emitter under vendor/emit in a separate
build. Run `./check.sh types` for those two fixtures and their bypass.
Use `./check.sh stems` for the one-byte stem fault and
`./check.sh replay seams` for path selection and CSS retries.
Run `./check.sh guards` for the private cases and their targeted faults,
including the missing flag, text tie-break and charge overrun. Run
`./oracle/audit.sh sort` or replace sort with the changed implementation.
This samples at most 40 mutations on two workers. The first stage for
sort, export and parts builds only that file's relevant vectors and K
tests. The second replays the group on survivors. Run `./check.sh receipts`
to verify the current audit hashes. The default comparison also verifies
them after running the tests. Earlier samples in oracle/audit retain
their original pins and scope in research.md.

After the adapted suite the driver copies the installed CLI into a
scratch Rust test target. It enumerates every direct binding named by
those four modules and fe.rs. Each must have a matching test. Muting the
binding for that test must change its outcome. A clean control and the
full set of expected named failures are required. This checks the
adapter calls independently of the stock suite's existing failures.

The helper counts below exclude generated bindings, captured data,
unchanged vendored dependencies and the Rust retained in the disposable
workspace. None counts as ported source.

| Scaffolding | Lines |
|---|---:|
| Rust capture, comparison and benchmark code in oracle/*.rs | 1,719 |
| Rust fragments in oracle/adapter/*.rs, including capture-only views | 934 |
| Group Python, shell, Wasm runner and K test helpers in oracle plus check.sh | 1,846 |
| Additional vendored Plan view in vendor/emit/oracle/adapter/view.rs | 95 |
