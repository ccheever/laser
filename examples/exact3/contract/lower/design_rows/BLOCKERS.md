# Design rows

## Friction

* Each mutable slice needs its own edit keyword. Writing
  `edit kept, omitted: Slice[u32]` produced
  `[LSR1003] cannot write to read-only slice parameter omitted`.
  I used `edit kept: Slice[u32], edit omitted: Slice[u32]`. A
  group annotation could cover both if the syntax distinguished it.
* For a prefix of writable storage, I wrote
  `edit dst: dst.as_mut_slice().take_mut(0)`. The shorter
  `edit dst: dst.as_mut_slice().take(0)` gives
  `expected MutSlice[u32], found Slice[u32]`. I wanted the slice
  operation to infer the writable loan from the edit argument.
* For growing scratch IDs I used a caller loan
  `edit ids: Slice[u32]`. I wanted to grow an Arena in K and call
  `cl_rows_grouped(keys:,edit dst: ids.as_mut_slice())`.
  The compiler reported `[LSR0107] Error line 4473:3 (1186245..1186306): unknown Arena method \`as_mut_slice\``.
  The caller provides one disjoint ID per occurrence.
* The original class cross product had nested loops in
  `cl_control_roles_rows`. The output included
  `new.cl_control_roles_rows (function 283), declared on K line 3629: Lean cutpoint check failed. Function not proved. See loops on K lines 3633, 3637, 3639, 3643.`
  Splitting the work into cl_dr_extend and cl_dr_given handles this.
  I would prefer an indication of the conflicting loop invariant.
* A K record name left in a comment must not count toward the import
  list. The minimal projection `from "types.lsrk" import ClRow`
  followed by `// ClRow` and an unrelated scalar function produces
  `[LSR0202] unused import \`ClRow\` from module \`types\` (Go/Roc hygiene rule)`.
  The trimmed mutation runner now excludes comments. A generated
  import list based on lexical uses would save this pass.

* Putting validation, symbol lookup and literal scanning into the same
  cl_rows_select loop caused a Lean cutpoint failure. Splitting the
  walk into cl_dr_candidates, cl_dr_any_word and cl_dr_literal_hit
  verified. An invariant diagnostic at the offending edge would help.

* After adding the shared filter call to cl_rows_class, Lean reported
  `cl_rows_class (function 465) failed Lean cutpoint check`.
  Adding `facets fuel` did not change that result. I extracted the
  second traversal into cl_rows_class_copy and kept the capacity
  checks. The build then passed. I would prefer to keep the declaration
  and copy loops in the same function.
* Taking an empty shared slice of names and later editing names in
  the same lexical test produced `[LSR1003] aliasing conflict on names`.
  I used a separate empty input. Ending the loan after its last read
  would make that extra fixed array unnecessary.

## Producer boundary at 03cc742837

The shared syntax reader now serves Fonts::of. The grouping and query
APIs still receive detached attributes and rows. The new cl_rows_lend
borrows published handles in K and checks the active job, scope, shapes,
bound context, ticket and capture. The Rust query does not expose
these inputs. An owner that can pass them together and release the
stored syntax, names, scopes, shapes, files and fonts is still needed.

The lexical table serves inner lets. The caller still supplies root
lookups and opaque Typing::pushed operations. The checked type store
interns full structural identities. Shape-member lookup still needs a provider answer. Ternary
unification now uses the K algebra provider for detached operands. The shared
style request dispatches pins, direct checks and value requests.
The measure and declared stores resolve the font callbacks. The
private style_value continuation, conditional class pairing, token
and face checks and shown_errors still need the same bound context
as profiles, fold and bind. The published message store handles
selected text and origins after substitution. See NOTES.md for the
concrete inputs missing at each interface.

The parent CLI staging step initially raised
`AssertionError: CL_TAGS_BAD`. The group now selects that declaration
only in standalone builds. Tags supplies it in the parent. Staging
the parent CLI modules then succeeded. The native stress runner
also rejected an older library digest after the loan source changed.
Rebuilding with the current source passed all seven tests.

## Earlier generation report at e8e8008207

One capability holds theme/rows.rs at partial, 1,211 physical lines
counted once. The capture needs to keep a typed design generation
from scan through later calls to check and first_failing. That includes
the live syntax, typing, declared fonts and bound context addressed by
ClRow. The file size is the credit held back, not a measure of Rust
work remaining. The other two assigned files have no such dependency.

The lead now supplies visit IDs, cached name table handles, class
sources and tuple text selection. Each works within one invocation.
A ClOccurrence refers to an external Expr. Neither ClDesignState nor
ClThemeStore contains a callable LowerCx, and a ClClassSource alone
does not synthesize a conditional attribute. The detailed missing
loans and replies are in NOTES.md.

The design writer supplies the K leaf visitor and word scanner.
Its retained scan and bind functions still lack a callable generation
carrying these payloads. Scope and shape services, the quiet sink and
the provider objects still live in Rust. See NOTES.md for the requested
producer interface. File observations are Path::canonicalize,
std::fs::metadata and Metadata::modified. K issues and checks each
request and short-circuits on a changed resolution.

[The small case](repro/capture.lsrk) isolates the direct Rust bridge.
From this group with the lane environment loaded, run

    mkdir -p "$LANE_ROOT/scratch/repro"
    cp ../types.lsrk repro/capture.lsrk "$LANE_ROOT/scratch/repro/"
    cd "$LANE_ROOT/scratch/repro"
    "$LASER" build capture.lsrk --release --lean --static-lib libcapture.a --emit-abi abi
    grep cl_rows_store abi/capture.{h,rs}

On 3214567e49a7 the build succeeds. The two generated lines are

    abi/capture.h:uint32_t laser_cl_rows_store(LaserArena * rows, uint32_t attr, bool *out_ret);
    abi/capture.rs:    // C only. No Rust ABI for cl_rows_store.

A generated Rust owner with typed generation loans would enable the
direct arena route. Borrowed arenas already work inside K. An owner
entry on its own cannot materialize the missing provider payloads.
The actual integration dependency is the shared producer described
above. The repro only shows why exporting its arena directly to the
current Rust caller does not provide that bridge. The overlay uses
disjoint slices and invocation-local arenas for now.

## Shared checks at e8e8008207

The parent coverage audit now passes. The earlier bundled.rs
disagreement no longer blocks this checkout. Parent assembly stops
at groups.py:63 with
`ValueError: unreviewed vendor difference: controls/vendor/color/common.lsrk versus vendor/color/common.lsrk`.
The check exits 1 before compilation. The shared gate stays enabled.
See joined.json for the run and tool identities.

## Joining 03cc742837 in scratch

The earlier controls vendor conflict has cleared. Joining the K files
listed in the parent manifest succeeded. The first adapter run reported
`ModuleNotFoundError: No module named 'adapter'` in expressions.widen.
The child now sees the staged expressions oracle. The next failure was
`assert code.count('        let bytes = asm.finish();')==1` in the
collections installer. Expressions had already extracted that same
Plan interner. The scratch PlanBuilder forwards collection_body to
expressions_body. The collections lookup spelling also changed when
Functions::get began returning its pair by value.

The installer check reported eight missing parameter calls and one
extra cl_motion_tokens_and_var_tokens. The scratch join invokes the
params group's current install function. The parent's required.tsv
count check and stock test suffix checks both remain enabled.

The first Rust compilation then reported E0425 on cl_expr_typed,
cl_expr_function_index, cl_expr_function_lookup, cl_expr_occurrences
and cl_expr_clear_visits. It reported E0308 in resource_args.rs and
states.rs and E0599 in values/style_syntax.rs. The compiled lower
target failed with nine errors. I stopped its dependent build after
that failure. The next join includes expressions/visits.lsrk and
projects the ordered pairs for Graph::project through the K function
lookup. States and values take the pair by value in scratch. The
group script owns these staging changes. The parent checkout and
its shared test expectations remain unchanged.

The staged join passed with 558 inputs at 8f9cfc2ecb. All 32 suites
and probes passed their parent gates, including the separately enabled
width and session cases. See joined.json and oracle/joined-suites.tsv.
These changes address scratch integration only. The live capture
boundary above remains open.

## Audit follow-up

* The position test initially failed with `[LSR1003] aliasing conflict
  on attrs`. Moving the shared empty slice after the writes ended
  that conflict. The trimmed standalone join still needs ClValueScope
  through a shared service. Dropping its declaration gave
  `[LSR0101] unknown type ClValueScope`. The join keeps that dependency.
* The original lexical limit test with the correct expected result
  failed at depth 65,536 with left 4294967295 and right 131075.
  cl_rows_lexical now resolves checked frames without allocating
  VM slots. The test passes at 65,534, 65,535 and 65,536.
* A scratch Rust replay initially shadowed an output slice with a
  local named bytes. rustc reported E0596. A distinct name for the
  recorded bytes fixed it.
* The first full run with the new sample digests passed the million
  comparisons and then printed `Checking tags`. Importing check from
  the reusable mutation selector executed the parent driver. I stopped
  that unintended run and isolated the command-line imports. The
  selector preflight loaded all three current digests without importing
  check. A standalone invocation passed all three typing tests.
* Ternary unification and nested let resolution are now in K.
  The long-lived capture, checked root and member lookups, quiet
  design binding, conditional classes, value and font providers and
  shown-error substitution still require the interfaces in NOTES.md.
  Class-bearing Rows::of calls also need a shared style projection
  from style_hosts to avoid projecting the table separately per call.

## Design and Folding at aa4e82d684

* The preview test's call on a byte literal failed with LSR0107.
  I wanted to take a prefix directly from `b"e!!w!!"`. Naming that
  slice `messages` and passing `messages.take(limit)` worked.
* The first preview sweep reported `8 seeded, 6 refused, 0 timed out,
  2 SURVIVED`. Both faults rejected an exactly sized header before
  the next writer failed. The new tests check the bytes committed
  by the first writer. The first token sweep reported `8 seeded,
  7 refused, 0 timed out, 1 SURVIVED`. The new case puts an invalid
  forward edge outside the reachable subtree. The two repeat samples
  each reported `8 seeded, 8 refused, 0 timed out, 0 SURVIVED`.
* The joined check initially reported `error[E0432]: unresolved
  import crate::asset_document` and `error[E0433]: cannot find
  asset_document in the crate root`. Cargo stopped contract-lower
  after eight errors. I stopped its dependent build. The parent
  stages assets/oracle/adapter without the document module installed
  by assets/oracle/integrate.py. The group runner now copies the
  published document.rs verbatim into the scratch crate and declares
  that module. The previous patches for expression loans and graph
  calls are gone. The parent runner and its assertions are unchanged.
* The group now uses the shared Design and Folding records for
  materialization, rejection and dependency selection. The published
  response writer consumes a checker result. The detached design
  supplies neither the source book nor the retained job. The exact
  remaining producer requests are under “For the lead” in NOTES.md.
* The archive run at 60a3440e2d passed 751 parity cases and refused
  65 targeted faults, then stopped at `error: suite.forma_materialize:
  Wasm Arena, Pool and Handle values must stay inside a call. Export
  a function that operates on caller slices.` Both forma_materialize
  and forma_probe_fold lend arenas internally. The Wasm join changes
  only those two declarations from `pub fn` to `fn`. All 747 group
  exports passed under Node. Ideally the flat join could select a
  public ABI independently of the internal module visibility.
* The next parent run passed the 205 lower tests, 177 origin tests
  and 25 eval tests. The CLI build then stopped at `error: couldn't
  create a temp dir: No space left on device (os error 28)` in
  exact-origin-state. I stopped the remaining work from that run
  and restarted the full joined check once storage was available.
  The repeat passed the CLI suite and every remaining parent check,
  including all three width cases, both session cases and 25 probes.
  See [joined.json](joined.json) and the [suite totals](oracle/joined-suites.tsv).

## Quiet row checks and declared identities at 9103dc16d5

### Friction

* The new catalog test originally read `old>>32==1`. K reported
  `[LSR0010] mixing operator precedence classes requires explicit
  parentheses`. I wrote `(old>>32)==1`. For the catalog buffers
  `edit names,slots,book: Slice[u64]` produced LSR1003 on book and
  LSR0105 on slots. Each loan now has an explicit edit modifier.
* The first sweep of answers.lsrk gave `8 seeded, 6 refused, 0
  timed out, 2 SURVIVED`. A maximum weight of 65,535 caught the
  strict boundary mutation. The second sweep gave `8 seeded, 7
  refused, 0 timed out, 1 SURVIVED`. A malformed header must leave
  a prior book untouched. I added a nonzero sentinel and tested an
  odd number of ends with the truncated count. The last run and
  the checks.lsrk sweep each refused all eight changes.
* The stock probe showed that a numeric font-family arm is dynamic
  and allows the row check to continue. I stopped the initial harvest
  after the parity and fault tests, kept that case, and added a CSS
  escape which fails family_names. The clean archive checks that the
  first three rows produce a diagnostic and the last is deferred.
* The first joined run reported LSR0102 on plan_builder_empty,
  plan_builder_new, plan_bindings_of and the kernel scale and style
  calls from collections. The collections link helper supplied these
  imports. LSR0202 and LSR0203 then identified two name collisions
  with the params group's private ks_scale_column and ks_scale_evaluate.
  Only the scratch params definitions and their callers were renamed.
* The first joined Rust compile stopped with four E0425 errors,
  missing cl_assets_plan_profile, cl_assets_plan_family,
  cl_assets_plan_stack and cl_assets_plan_sound. I stopped the
  dependent build and staged the assets group's separate builder.txt
  through its own Plan root selector. The parent test runner, required
  call traces and stock test sources remain unchanged.
  The 642-file join then passed all 32 suites and probes. The
  parent lower trace contains cl_rows_ask. The retained-query probe
  also exercised the catalog build and lookup, including skipped
  calls and replaced answers for all three entries.

## Second independent review

### Friction

* The new refusal test initially used `var out: FixedArray[u32,3]`.
  K reported `[LSR0002] expected binding name; found out`. I named
  it records. Holding `let empty=attrs.as_slice().take(0)` across a
  write to attrs then produced `[LSR1003] aliasing conflict on attrs`.
  I used a separate empty input. An empty borrow could avoid locking
  the original array.
* Python splitlines treated U+0085 as the end of a record. The replay,
  sample selection and evidence count now use LF as the sole JSONL
  delimiter. The first Wasm probe counted a literal backslash-n in
  the export marker and stopped at `assert count`. After correcting
  the escape it executed every selected test.
* The first inheritance sweep hung on line 76, scanning=true after
  dropping a row. It restarts at zero forever. A ten-second Node VM
  limit on the same Wasm module produced ERR_SCRIPT_EXECUTION_TIMEOUT.
  I stopped the stuck process. The replacement sweep applies that
  guard from the start. Only mutation replays run inside the timer.
* The control_roles sweep first reported `40 seeded, 38 refused, 0
  timed out, 2 SURVIVED`. Lines 75 and 130 lacked a style name in
  a non-class attribute and a ternary with no authored accent.
  Both now have paired Rust inputs and permanent mutation probes.

### Very large view projections

The reviewer identified a theoretical limit in View::word and
View::attributes. A projected byte offset of 4,294,967,296 exceeds
the u32 ABI and id() cannot represent it. Total slice lengths for
multiword rows also have to fit. This was not exercised at that size.
The buffer growth helper already saturates. A complete streaming
solution needs a persistent K session for class expansion, inherited
accents, first-use order and coalescing across windows. Independently
publishing warnings for each window would duplicate or reorder them.
The confirmed rows retain the reviewer's scope and this limit remains
open.

### Retention boundaries

The initial 40-fault retention sweep refused 37 faults and left three
survivors. A reversed literal walk must reject a dangling let even if
an unrelated string precedes it. Two different structural keys can
collide at hash slot four in a five-slot table. The new tests compare
both sides of each decision and the deliberate faults drop the stack
check or change the conjunction in cl_dr_same_key. The final kind test
at line 106 is implied by validation and earlier returns. Its proof is
in mutation-survivors.tsv.
