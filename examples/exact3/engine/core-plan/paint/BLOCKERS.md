# Paint group

## Friction

### Reader cutpoints

An outer source loop containing a nested search through style choices
and several continue paths was accepted by check. Verify --lean reported

    paint.cp_reader_paint (function 61), declared on K line 1667: Lean cutpoint check failed. Function not proved.
    LEAN CERTIFY_FAILED (1254.15 ms, 373/703 sites Lean-certified, fail-closed mask applied)

The original loop remains in scratch under cp_paint_fpvodisu/paint.lsrk.
Split the linear search and single-source projection from the outer loop.
I would prefer the diagnostic to name the branch or back edge.

The nested reader in paint.rs uses one search per Source. This is the
loop shape from the failing K reader, with the non-search arms omitted.

    for i in 0..<count:
        let at=4+(first+i)*6
        let ordinal=rows[at+1]
        var words: u32=0
        for j in 0..<props:
            let p=4*j
            if properties[p]!=ordinal: continue
            words=properties[p+1]
            break
        if words==0: continue
        if words>2: return 1

I wanted to keep the property walk next to the source dispatch. No Rust
fallback was necessary. I have not established that the reduced loop
alone fails on the new pin.

### Borrowed output prefixes

I tried to lend the exact required capacity to the warning formatter
with `edit text: text.as_mut_slice().take(full.len)`. The read view
loses its writable type. With `fn fill(edit a: Slice[u8]) -> u32` a
corresponding minimal call is

    var buf: FixedArray[u8,2]=fixed_new()
    return fill(edit a: buf.as_mut_slice().take(1))

The original diagnostic was

    [LSR0105] argument `text` of `cp_paint_translate_warning`: expected `MutSlice[u8]`, found `Slice[u8]`

It was followed by aliasing errors for subsequent calls on the same
buffer. I used separate fixed arrays for exact, short and full writes.
A mutable prefix with a scoped borrow would avoid duplicate arrays.

### Field spelling and float constants

A compound length and eq_at guard left the 40 spelling checks residual.
A separate `if name.len==4:` around the comparison let Lean certify them
in isolation. I wanted the short compound form to carry the length fact.
For press thresholds and transform pivots I used typed binary32 locals.
Update 3 fixes literal widening. The explicit local types remain.

### Rust build graph

The first adapter build failed before the tests ran.

    error[E0432]: unresolved import `crate::paint_ffi`
      --> engine/core-plan/src/paint_field.rs:41:5
    error: could not compile `exact-core-plan` (build script) due to 1 previous error

The host admission generator imports paint_field.rs separately. Its
scratch build script now links the same K library as the runtime.
The prior unmodified stock logs and emitted ledger remained available
for the retry. No change was made to the pinned source tree.

## Stock dependent

Running cargo test --offline --locked --no-fail-fast -p exact-core-plan
-p exact-core-link -- --test-threads=2 against the pin failed before tests.

    error[E0063]: missing field `clipboard` in initializer of `Links`
     --> engine/core-link/examples/../tests/fixtures/body.expr:1:1
    error: could not compile `exact-core-link` (example "seed_state_clips") due to 1 previous error

Preserve the examples. Use exact-core-cost as the real dependent for
both builds. It also consumes exact-core-link as a library.

## Pinned stock census blocks integration

The unmodified exact-core-plan tests reported

    test app_and_declared_fixture_plans ... FAILED
    census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
    error: test failed, to rerun pass `-p exact-core-plan --test census`

The stock command and ledger were left intact. The adapter reruns this
case and compares the SHA-256 of both emitted candidates.


The stock candidate counts 83 apps, 103 plans and 16 fixtures. The
committed census.tsv begins with 81 apps and 101 plans. The additional
plans are frame and web-fixture/routes/appearance. A difference on stock keeps
rung 3 open even if the candidates match exactly.

## Missing production links

The binding facts used by paint.rs and baked.rs still require the styles
group's guarded forms, linked declarations, open translate parser, theme,
style and metric dispatch, plus the core literal parser. These are
separate writers. The existing bytecode and links projections can
supply individual literal and forest decisions. They cannot resolve
the whole declaration. Session, windows and core also need to wire
property and generation reads and consume turn writes. In the interim
the partial port takes table inputs. Rust still walks the plan, mounts
the values and publishes the writes in the adapter.

## Lead join

At 9a723f226 the combined.py join reported

    ValueError: SC_NONE defined in both sites/vendor/schema/selected.lsrk and native/vendor/join0.lsrk

A separate diagnostic without native failed with unknown base_read_decimal,
base_padded and PLAN_CODE_LAYOUT. Neither group is owned here. The
smaller linked test with the actual bytecode and links functions passes.
