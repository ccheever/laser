# Entry blockers

The ledger assigns 3,622 lines to eight unfinished files. The counts
below cover whole files held below complete or replayed. Several
functions within each source file are already running in K. The
dependency boundaries follow [PLAN.md](../PLAN.md) and
[NEEDS.md](../NEEDS.md).

| File under contract/lower | Lines | First unavailable producer needed for this file | K input |
|---|---:|---|---|
| src/lib.rs | 1,273 | Prepare a checked element and its ordered child visits against the active Plan builder. The elements group is absent at 31a620780c. | [Nested prose](repro/lib.lsrk) |
| src/entry.rs | 617 | Supply a checked expansion after component admission, including a fresh inline expansion on fallback. | [App with action and nested controls](repro/entry.lsrk) |
| src/cx.rs | 153 | Resolve the captured design rows and retained scan against the generation that created them. | [Two scans reusing row numbers](repro/cx.lsrk) |
| tests/attr_cuts.rs | 548 | Publish a checked list element and its attribute rows in an encoded Plan. | [List](repro/attr_cuts.lsrk) |
| tests/attr_cuts/legacy.rs | 190 | Publish the legacy tint binding on the actual owner element. | [Tint](repro/legacy.lsrk) |
| tests/attr_cuts/press.rs | 172 | Attach the selected active class contribution to a button in the live builder. | [Class scale](repro/press.lsrk) |
| tests/llp1245_regressions.rs | 544 | Carry component state into the selected conditional arm of a checked list header. | [Header](repro/llp1245.lsrk) |
| tests/llp1254_001_data_and_svg.rs | 125 | Publish a conditional SVG child as checked static vector arms with sites. | [Icon](repro/llp1254.lsrk) |

Seven repros contain an actual source and expected Plan digest from
[fixtures.tsv](oracle/fixtures.tsv). They take a named Web lowering
operation that fills 64 ASCII hex bytes with SHA-256 of Plan.encode().
The context repro takes a resolver for two distinct design rows with
the same index in independent generations. Run `laser check` on a
file alone to see LSR0105 requesting the concrete call. These are
open integration examples. The missing target is a producer dependency.
The compiler behaved as documented. A scratch caller with a rejecting
target type-checked each signature. No stand-in supplies successful
output or earns coverage.

## Owner binding length

[owner_length.lsrk](repro/owner_length.lsrk) isolates a separate
compiler limitation on Laser 3214567e. Build a copy in scratch with
`laser build owner_length.lsrk --release --lean --owner ClReproLength --emit-abi abi --static-lib liblength.a`.
The generated Rust method contains
`if arg_bytes.len() > i32::MAX as usize { return Err(Error::Bounds); }`
before passing a u32 length. The ordinary slice ABI uses u32::try_from.
This affects a single key or capture payload in lib.rs and cx.rs.
The two rows overlap those in the table. No multi-gigabyte allocation
was needed to inspect this check. There is no wide-field streaming path
in the current owner adapter. The flat diagnostic projection also
requires u32 offsets within each individual pool.

## Friction

* The first batch tests failed with LSR1003 because the empty view
  kept a shared borrow across row initialization. A distinct one-word
  buffer supplies the empty slice. LSR0105 also rejected an edit of
  `order.as_mut_slice().take(19)` because take returns a read loan.
  The short-output case now uses an actual 19-word destination. A
  mutable prefix operation would express this without a second array.
* The generated owner binding length check above prevents the natural
  u32 slice interface. Use the same length conversion for ordinary
  calls and owner methods.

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

## Earlier aggregate build before the three owner and diagnostic files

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
retained. These numbers describe the earlier six-file entry build. The current
645-file scratch verification on the same pin certified 36,748 of
58,450 sites with 21,702 retained. Its source hashes are in
entry/oracle/join_probe.json.
