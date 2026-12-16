# Collection lowering

This group owns the seven rows in [coverage.csv](coverage.csv). The table
is the interface plan. Coverage records which parts have executable evidence.

| Rust interface | K counterpart | State and lifetime |
|---|---|---|
| collection::check_collection_port | cl_check_collection_port | Borrow the first two declarations, return the first refusal with a complete diagnostic. |
| collection::check_reveal, row_list | cl_check_reveal, cl_row_list | Borrow view and literal projections during the call. K tracks row ancestry and matches targets. |
| File.fns, Attr and Expr | cl_col_document | Project one file or ordered slice. K builds the use index, visits the selected body, tracks authored flags and reads literal bits. |
| Scope, Ty and Checked | cl_col_lookup, cl_col_key, cl_col_shape, cl_col_coerce | K resolves names across frames, decodes item types and checked fields and selects the argument conversion. |
| Lowerer and builder | cl_col_body, cl_col_commit | A checked region lends its pending body to the builder. The returned code ID and the eight receipt words complete the same request. |
| Lowerer::bind_keep_mounted, check_collection | cl_bind_keep_mounted, cl_col_publish, cl_check_collection, cl_col_report | Borrow types, attributes, expanded children and style resolutions. K selects the property, flow constraint and earliest failing span. |
| origin::FinalizeAccount | ClOriginJob and cl_col_job_finish | Entry lends the mutable candidate to the finalizer once. K owns request identity, cancellation and publication. |
| origin::Origin, state, finalize_account | ClCollectionOrigin, cl_col_job_prepare | One job owns the descriptor and optional pending operation until return. |
| Origin::new, OriginState::new | cl_origin_new | K selects a single declaration. The input generation retains syntax and spans. |
| OriginState | ClOriginState, cl_col_job_read, cl_col_job_draft | K indexes reads and drafts and owns the job receipt. Rust lends table storage and typed rows. |
| OriginState::serves, set_paging, set_action | cl_origin_serves, cl_origin_set_paging, cl_origin_set_action | Selected descriptor owns the source and current paging and action IDs. |
| OriginState::has_write, list_pitch, set_region | cl_origin_has_write, cl_origin_list_pitch, cl_origin_set_region | Span tables belong to the generation. The descriptor keeps the last matching estimate and region. |
| Lowerer::declare_origin | cl_col_job_prepare, cl_col_job_named, cl_col_symbols, cl_col_slot_owner, cl_col_binding | K walks actions, bounds each path, allocates outcomes once per named write and prepares schema and status rows. |
| Lowerer::origin_subject, origin_status, origin_write | cl_origin_subject, cl_origin_status, cl_col_write_visits, cl_col_instruction, cl_origin_write | K orders arguments, slots, marker bytes, local saves, loads and releases. The expression builder owns nested code and the plan owns completed rows. |
| Origin::encode, OriginState::encode | cl_col_order_field, cl_col_job_header, cl_col_job_save | K selects authority, order, served mapping, partition and frame. On success the caller owns the admitted plan and bytes together. |
| work::Work and declaration, schema_fields, bounded_sites, argument_fields, status_slots, status_reads, window, sites, encodes | cl_col_work, nine u64 counters in that order | K charges visits through ordinary failure. A trap discards the job and leaves charges unknown. |

The work helpers `source`, `visits`, `counted`, `admitted` and
`compile_account_work` use cl_col_fixture and cl_col_trial. K requests
the syntax, type, analysis, lowering and Plan operations in order,
checks the site count and decode comparison and chooses retries or
repeated passes. The host keeps Rust objects live and measures elapsed
time. cl_col_filter_visits and cl_col_rescan perform the adverse
traversals. cl_col_descriptor_bound and cl_col_admission_bound decide
the bounds. See [the adapter](oracle/adapter/work.rs) for the requests.

Build in the order of [PLAN.md](../PLAN.md). Join foundation and its
dependencies once before this group's files. Run `./check.sh` with
RUST_TREE set to the Exact3 checkout and the tool and cache variables
from PORTING.md. The performance command is `./check.sh bench`. Its
workload checks the first declaration on a target without a port.
Compare alternating optimized elapsed samples and peak process RSS on
the same input. No production performance threshold is inferred.

## Current boundary

The table describes the target. Today the flat K calls in
[NOTES.md](NOTES.md) borrow checked data for one generation. Each call
uses caller-supplied scratch or job state. The symbol interner also
allocates a private K arena and discards it on return. K selects the
declaration, bounds action paths, indexes the named results, computes
entity flags, derives the argument and local order, writes site and
status bytes, validates source pointers, and selects the envelope frame.
K checks the list axis, layout, keys, reveal, nested bounds, template
shape, insets, point ranges and stability across resolved theme modes.
It chooses matching length entries and alias requests and normalizes
the tagged dimensions supplied by the kernel. K stably sorts field
pointers and chooses the first span for overlap diagnostics. K also
indexes read spans and draft shapes, folds the point constraints of
ternary leaves and orders shorthand insets. See NOTES.md for the
index lifetimes and growth protocol. K interns schema, path, source and
argument names, resolves order fields, checks inverse slot mappings
and selects the IDs, messages and authored spans for 34 collection failures.

The shared occurrence, function, class, theme, typed body and binding
services supply the records used by this group. K selects the kept
class rows, filters inline overrides, visits attributes in margin
priority order, resolves margin references and looks up function/body
pairs. It selects tuple defaults and varying bits. K emits checked
leaf and literal list bodies and publishes validated keep-mounted
bindings. Each origin write gets ordered field visits. The assembler
appends K leaf instructions in that order. K emits the conversion and
local instructions, patches any jumps from nested expressions and
finishes the record before interning it. Only complete bodies are
interned. See [the handoff](NOTES.md) for lifetimes and open interfaces.

The syntax reader indexes expressions and attributes using the shared
file lease. A standalone attribute slice is projected through one style.
Function selection uses the body's node in the file projection. K reads
lexical bindings under the active scope, follows optional and bounded
item types, finds fields in declaration order, and chooses the directed
ID conversion for each write. K validates the builder's pending body,
generation and completion before returning its type. K interns code
against the live index, checks a binding batch against the byte pool,
and reads the admitted range through Plan's table codec. The linked
kernel style module supplies host names, scale values, the math
evaluator and the StyleValue point codec. K selects whole scale names,
groups substituted products and rejects unresolved names. K decides
every window margin outcome after the style projection. Raw numbers
keep their f64 bits through the sign test. A negative subnormal can
round to negative zero in f32 and still needs a refusal.

The adapter interns each attribute name and its query together. The
K selector finds the first matching attribute for collection checks
and the final estimate for origin pitch. The document reader supplies
the literal bits, including nested negation. The bridge projects
nested expressions iteratively. An absent estimate and
a final nonliteral estimate both leave the window without a pitch.

The hosted adapter allocates typed Rust storage, projects syntax, lexical
frames and type facts, partitions inherited attributes, pairs conditional
arms, performs composite inference and folding, supplies theme callbacks and unresolved style codecs,
prints type names and the remaining reveal, margin and origin errors,
and uses the expression visitor for unprojected AST constructors.
The Rust builder applies K offsets, holds the typed Plan rows and
runs the caller's account operation when the K job requests it.
Rust serializes the ordinary GUI plan for transfer. K opens that
projection, validates the declaration, writes the complete collection
envelope and supplies the fields used to install the typed result.
The three variants have exact byte and refusal fixtures in
[envelopes.jsonl](oracle/envelopes.jsonl). K does not yet
publish an entire lower result. The Plan, types and theme producers are
discussed in [research.md](research.md).

## Reproduction

Run `./check.sh` from this group in the Laser repository. Provide LASER,
LASER_LEAN_CHECK and K_PIN from the compiler environment. Set RUST_TREE
to the pinned Exact3 checkout or supply EXACT3_BASE. If the reference
has no Git metadata, supply EXACT3_PIN. CARGO_TARGET_DIR and LASER_CACHE_DIR
can point at writable scratch directories. Use RUSTUP_TOOLCHAIN=1.100.1.
The launcher clears PYTHONPATH. Staging loads the lead's Python
helpers from the same checkout and restores any caller modules it
temporarily replaced. The driver compares all shared vendor/base K files with published
snapshots, prints their versions and rejects unpublished copies.
The check uses offline locked Cargo, rustc, Python 3.9+ and Node.
Reference Cargo artifacts live in CARGO_TARGET_DIR/reference. The
instrumented lower and types crates get a new hosted directory per
run because Cargo cannot track the external K archive in the wrapper. It builds
the unmodified reference, compares vectors, verifies and builds K, runs
three-arm parity and seeded mutations, runs the Wasm tests and builds
a scratch Exact3 tree against the generated static ABI. The original
Rust test files stay unchanged. Eight work cases are also run against
the alternate K helpers. Binding tests are counted separately from
the Cargo suites. Each of the 97 bindings in oracle/adapter/entries.txt
and the 14 additional entries in oracle/providers.py must
return from K in a positive run. A second run of a selected case
bypasses that binding. The selected test must fail and its trace must
show the skip. For the diagnostic and seven job operations a further
run replaces the answer after K returns. It must also fail.
The per-binding outcome is in evidence.json, written
after the checks pass. The directory printed on the first line holds
evidence.json, theme-evidence.json, providers.json, the build tree and diagnostics.
The check leaves tracked files alone. In a staged group with no
evidence.json it also provides a copy for the parent driver.

* `./check.sh build` verifies and builds the K static library without
  a Rust tree. The driver stages the shared records and services in
  scratch for the native, parity and Wasm builds.
* `mkdir -p "$TMPDIR/services" && python3 -B oracle/providers.py "$TMPDIR/services"`
  builds the extra pre-lowering library without Rust. The hosted
  overlay uses it to drive the K statement cursor, expansion, formatter
  and served collection checks. Rust projects tokens, parses children,
  supplies name membership and carries diagnostics back to the caller.
  [providers.json](oracle/providers.json) records the source and input
  hashes and the separate Lean count.
* `./check.sh replay` needs no Rust checkout. It tests committed vectors.
* `./check.sh record` regenerates the JSON lines from the reference.
  Compare vectors.jsonl in the printed directory with oracle/vectors.jsonl
  before accepting a new reference.
* `./check.sh bench` runs the two implementations with alternating order.
  This is the only release Cargo build. It disables thin LTO so the
  standalone rustc invocation can link the benchmark on macOS.
* `python3 -B oracle/adapter/audit.py BUILD` replays each assigned test
  separately using the Cargo executables in BUILD's contract-lower.log.
  Compare its output with [the trace table](oracle/reach.tsv). A dash
  means no traced stage. A trace proves that stage ran at least once
  in that test. It does not imply every input reached every stage.
  Names starting with ct_ and cs_ trace upstream type and syntax
  checks. Of 51 cases, 40 reach lowering and 11 finish upstream.
  The syntax_services test also compares 169 parse or format calls
  with the reference, including diagnostics and spans. Only
  the 22 production files listed in sources.txt go to the parent.
  Stage the kernel sibling and Plan operations using the parent helper
  described in [NOTES.md](NOTES.md). With its output in PARENT and the
  main check in BUILD, run
  `python3 -B oracle/parent_wasm.py "$PARENT" "$BUILD"` to replay
  the five shared-service tests on the combined WebAssembly join.

The seeded input check covers reach lengths, GraphQL root names, served
fetches, field pointers, duplicate declarations, draft cache operations
and subject membership, plus diagnostic IDs, text, spans, name interning,
theme tuples, complete expression bodies, instruction fragments, field
ordinals, conversions, key types, lexical lookups and first and last
attribute positions. Each generated body case also checks a record with
a forward patch and one write instruction against the Plan assembler.
The index tests compare both raw and job lookups with Rust HashMap
and HashSet and record insertion times for 1,000 to 64,000 distinct drafts. The companion
`python3 -B oracle/theme.py BUILD --bypass` in the main check compares complete
theme expressions and aliases with the private Rust function. It uses
the build's Cargo JSON, K archive and generated binding. The results
are in [theme-evidence.json](oracle/theme-evidence.json). This also
checks all five host columns, numeric narrowing, including the zero
sign after rounding, point margins against StyleProps and the full
window_margin result against the unmodified private implementation. The grouped
sum probe bypasses the six linked entries one by one. It verifies the
point result before the host can retry via the original codec.
Compare NaN results by class. Here a NaN input narrows to positive zero,
so the expected result has exact bits, as do the other non-NaN results.

The Work predicates return 0 for false, 1 for true and 5 for arithmetic
overflow. The bridge restores the checked Rust panic. Ten reference
vectors use the original predicates under catch_unwind. A native test
also checks the successful maximum visit count and its first overflow
with one more distinct argument offset.

To sample a changed implementation file, set TMPDIR to writable scratch
and CL_MODULE to its basename without the .lsrk extension. For example,

```sh
export CL_LOWER="$(cd .. && pwd)" CL_MODULE=assembly
kmutate "$CL_MODULE.lsrk" --root . --fast './check.sh fast' \
  --run './check.sh probe' --max 40 --jobs 2 --seed 13 --timeout 45 \
  --out "$TMPDIR/$CL_MODULE.tsv"
```

The envelope sweep uses a 240-second timeout for Plan parity.
The fast stage runs the selected native K vectors and private tests.
The three-arm probe handles faults that pass that stage. Both stages
use the mutated copy. The regular check uses the complete join. It also
runs oracle/refused.py with malformed loans, an empty search and a
failing occurrence provider. Each injected fault must fail its own test.

[mutation-pins.tsv](oracle/mutation-pins.tsv) records the sample origin,
compiler, source and row hashes and the replay inputs checked by
oracle/pins.py. A bundle hashes sorted relative POSIX paths, each
followed by NUL, the lowercase hex SHA-256 of its bytes and LF.
The retained samples preserve the earlier rows and compiler. Their
extra hashes describe the current replay inputs. See
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for the distinction and
[mutation-survivors.tsv](mutation-survivors.tsv) for equivalences and
later refusals.

## Size

The 22 production K files total 2,597 physical lines. The adapter,
including its installer, wrapper, work replay and binding audits,
contains 3,399 lines. Other oracle programs and check scripts total
5,313 lines including 2,168 in the K tests. The reproducers add
71 lines. Counts exclude data, generated bindings, reports and unchanged
vendor files. The hosted pre-lowering dependencies under oracle/vendor
add 9,300 lines of upstream K and 1,411 lines of upstream scaffolding.
Only the 22 production files count toward this group's port. The four
Rust integration files and the original work test module run from the
reference tree.
