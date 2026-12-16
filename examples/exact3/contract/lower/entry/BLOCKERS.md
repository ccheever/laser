# Entry blockers

Integration revision 31a620780c has no contract/lower/elements
directory. The lead's PLAN.md forbids claiming successful lowering
from a placeholder reply. The frozen interface and shared job and
Plan helpers work for the implemented callbacks. The unmodified suites
still require the Rust producers listed below.

* cx.rs has K option, stop and drain logic. The actual row, Left,
  declared view, design scan and retention payloads still live in Rust
  during an integrated invocation. The design and asset visitors must
  populate owned K stores in the same generation for full replacement.
* entry.rs needs general checked selective and inline expansions,
  component preparation, typed carried rows, real element and warning
  visitors, account finalization and CollectionPlan validation/encoding.
  The checked lease alone cannot run these operations.
* lib.rs needs checked declarations, expression and type lookup,
  actual builder table writers and the elements dispatcher. Package
  merge and reference decisions need the materialized Forma walk.
* attr_cuts.rs and its legacy and press modules require the complete
  attribute, vocabulary and mapped element walk. The press module also
  contains a parser-only rejection. llp1245_regressions.rs needs that
  walk, the Forma dial checks, state owners and reveal resolution.
  llp1254_001_data_and_svg.rs needs the type refusal, static data,
  SVG arm hoist and real element publication. All five run in a mixed
  adapter. Their full K replay is blocked.

These are producer boundaries in contract/lower/NEEDS.md and PLAN.md.
No compiler defect required a Rust substitute.

## Friction

* In a test, `var out: FixedArray[u32,1]=fixed_new()` produced
  `[LSR0002] expected binding name; found \`out\``. Used `indices`.
  Diagnostic results would read naturally as `out` but the token is
  reserved. No syntax change needed.
* Exporting a public dependency twice from two static libraries made
  the linker report `rust-lld: error: duplicate symbol: laser_base_compare`
  and the same for base_scalar, base_validate, base_reserve and
  base_append. Both libraries needed the helpers. The staged fold
  library keeps those functions private. A per-library ABI export list
  would make this simpler.
* A fragment assembled without cl_put produced
  `[LSR0102] Error line 364:5 (13201..13377): unknown K function \`cl_put\``.
  The replay now selects that dependency from the lead's join. Private
  top-level cross-fragment names still require assembly. A module API
  for internal imports would let the group request the needed names
  without reassembling the library.

## Aggregate build

At 31a620780c with compiler 3214567e the unmodified root assembly
does not apply collections/oracle/linked.py parent(source, work).
The 642-file join plus types.lsrk fails on the Plan builder and
kernel API calls in collections/session.lsrk and metrics.lsrk.
The exact output follows. Group checks can use reachable declarations
from the same source. Only the lead can edit oracle/groups.py.

check combined.lsrk (2 modules): FAILED (366705.14 ms, 8 diags, 11845/36158 checks deleted)
combined.lsrk:   [LSR0102] Error line 36776:3 (4869119..4869145): unknown K function `plan_builder_empty`
    hint: Declare the function or import it from its defining module.
combined.lsrk:   [LSR0102] Error line 36778:3 (4869187..4869339): unknown K function `plan_builder_new`
    hint: Declare the function or import it from its defining module.
combined.lsrk:   [LSR0102] Error line 36781:3 (4869494..4869587): unknown K function `plan_bindings_of`
    hint: Declare the function or import it from its defining module.
combined.lsrk:   [LSR0102] Error line 37262:3 (4893281..4893335): unknown K function `ks_scale_lookup`
    hint: Declare the function or import it from its defining module.
combined.lsrk:   [LSR0102] Error line 37285:7 (4894080..4894185): unknown K function `ks_scale_lookup`
    hint: Declare the function or import it from its defining module.
combined.lsrk:   [LSR0102] Error line 37325:3 (4895563..4895593): unknown K function `ks_style_value_new`
    hint: Declare the function or import it from its defining module.
combined.lsrk:   [LSR0102] Error line 37326:3 (4895596..4895674): unknown K function `ks_style_value_set`
    hint: Declare the function or import it from its defining module.
combined.lsrk:   [LSR0102] Error line 37328:3 (4895724..4895823): unknown K function `ks_style_validate`
    hint: Declare the function or import it from its defining module.

### Additional test friction

The large repeated string test used
`var dst: FixedArray[u8,262144]=fixed_new()`. Wasm clang refused it
with `stack frame size (262176) exceeds limit (65536) in
'laser_test_cl_entry_constants_1920'`. Retained the same test and used
`--wasm-ld-arg=-zstack-size=524288`. An explicit expected stack size on
a test module would avoid a target-specific linker option. No production
change was necessary.

## Collections helper in isolation

Applying only the collections parent helper resolved all seven missing
names. Two private functions in params then shadowed the style imports.
The two names and four local calls need qualification only in
params/vendor/kernel_flat.lsrk and params/kernel.lsrk. Details are in
entry/NOTES.md. The second check output follows.

check combined.lsrk (3 modules): FAILED (269390.19 ms, 4 diags, 12530/37855 checks deleted)
combined.lsrk:   [LSR0202] Error line 52:1 (1837..2012): unused import `ks_scale_column` from module `api` (Go/Roc hygiene rule)
    hint: Remove `ks_scale_column` from the import of api.lsrk.
combined.lsrk:   [LSR0202] Error line 52:1 (1837..2012): unused import `ks_scale_evaluate` from module `api` (Go/Roc hygiene rule)
    hint: Remove `ks_scale_evaluate` from the import of api.lsrk.
combined.lsrk:   [LSR0203] Error line 33992:1 (4764246..4764305): local function `ks_scale_column` shadows an imported function
combined.lsrk:   [LSR0203] Error line 34116:1 (4768756..4768823): local function `ks_scale_evaluate` shadows an imported function

## Candidate aggregate fix

Qualifying only those six sites before applying the helper resolved
both errors in scratch. Reproduce from the entry group with
`python3 -B oracle/join_probe.py`. The unmodified parent assembly
still needs the lead to adopt the fix. Scratch check output follows.

check combined.lsrk (3 modules): OK (256272.25 ms, 0 diags, 12530/37855 checks deleted)

The same three modules passed `laser verify combined.lsrk --lean`
on 3214567e. Lean certified 36,711 of 58,388 sites with 21,677 checks
retained. The verified source hashes are in entry/oracle/join_probe.json.
