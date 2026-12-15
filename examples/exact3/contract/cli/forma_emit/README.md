# Forma conversion

Interface contract for the binary modules at the Exact3 pin in [PLAN.md](../PLAN.md).
This is the target interface. See [coverage.csv](coverage.csv) for implemented subsets.
A writer borrows input synchronously and owns its cursor through publication.
The caller supplies disjoint initialized loans and releases them after consuming
the successful prefix. A negative i64 publishes nothing (-1 short, -2 malformed,
-3 overflow). Paths are OS bytes. Token and JSON text is UTF-8. A command owns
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
| Checked names, export lines, host tags, fallback pairs, axes and outside values | Export visibility, colour choice, five file bodies and ordered binding errors | Design lookup, checking, folded-value and vocabulary providers, non-colour conversion, path choice and writes |
| Design path, digest, regular entries with times, budget | Adjacent directory, validated filename, newest-first IDs, replacement requests, pinned eviction and next budget | DTCG, digest extraction, metadata and file calls, directory checks and read loop |
| Request tags, kind, prefix and borrowed operation fields | Marks eligibility, header and prefix diagnostics, sorted sources, entry decisions, operation JSON | Value decoding, directory I/O, baseline recognition, plan execution, isolated dispatch and enclosing response |
| Raw stylesheet, prior source and selected tokens | Parsing, ranked declarations, tokens, refusals, removed block and rendered block with line number | Marker path, compiler recheck, retries and writes |

The private packet starts with a little-endian u32 field count and two
operation words, followed by absolute u32 field ends, then the concatenated
bytes. See oracle/adapter for the individual shapes. K validates the spans
and text. Baseline entries instead use a biased 96-bit timestamp followed
by the original OS name. Writers can touch scratch before reporting failure.
Only successful prefixes are consumed. Admission owns its temporary byte
and end-offset arenas, and the CSS reader owns the compacted text and winner table.
The generated native binding and the Unix adapter are trial scaffolding.

## Reproduction

Source the lane environment before running these commands. Elsewhere set
LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, RUST_TREE,
LASER_PIN and EXACT3_PIN, with the pinned Rust toolchain and offline Cargo
dependencies. Use a dedicated target directory. Its parent holds the
disposable emit-tree workspace and logs.

- `./check.sh` builds native and Wasm with Lean, compares the reference
  sweeps and replays, seeds faults, runs the stock suite, checks fresh
  Rust captures against committed vectors, then runs the same suite over K.
  It writes evidence.json and returns failure if either suite fails.
- `./check.sh local` runs the above through the seeded faults, saving
  local.json under the target's forma_emit directory. `./check.sh replay`
  needs only committed K and vectors. No Rust source generates the K.
- `./oracle/audit.sh` samples additional faults in each implementation
  file. It reports surviving changes even for equivalent programs listed
  in mutation-survivors.tsv.
- `./check.sh bench` prints paired optimized timings, output capacities
  and bootstrap intervals. `python3 oracle/bench.py` summarizes samples.txt.

The imports file precedes the fragments listed in order. The base 006
snapshot, Forma core name and Lower source files are copied unchanged
under vendor alongside the Forma export spelling and CSS parser. oracle/deps.py stages reachable definitions. The adapter is applied only to the disposable workspace.
The reference capture compiles private CLI modules there with test
functions appended. The CLI tests themselves stay unchanged.

## Checking the boundary

The oracle captures the private generation, export, Op, CSS and plan
interfaces plus both generation fixtures that call contract types.
The last two use the sibling emitter under vendor/emit in a separate
build. Run `./check.sh types` for those two fixtures and their bypass.
Run `./check.sh guards` to test the private projection and table guards
and reproduce the individual mutations. Set FE_SAMPLE=2 to repeat the
new two-fault samples with `./oracle/audit.sh projection` and so on.
The complete check includes the targeted regressions. The rotating
kmutate sample is separate.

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
| Rust capture, comparison and benchmark code in oracle/*.rs | 1,099 |
| Rust fragments in oracle/adapter/*.rs, including capture-only views | 533 |
| Group Python, shell, Wasm runner and K test helpers in oracle plus check.sh | 1,000 |
| Additional vendored Plan view in vendor/emit/oracle/adapter/view.rs | 88 |
