# Paint group

## Friction

### Reader cutpoints

An outer source loop containing a nested search through style choices
and several continue paths was accepted by check. Verify --lean reported

    paint.cp_reader_paint (function 61), declared on K line 1667: Lean cutpoint check failed. Function not proved.
    LEAN CERTIFY_FAILED (1254.15 ms, 373/703 sites Lean-certified, fail-closed mask applied)

Split the linear search and single-source projection from the outer loop.
I would prefer the diagnostic to name the branch or back edge.

The smaller reproduction below still fails on 9d7587d8. It isolates
the shape of the property walk in paint.rs. Save it as failure.lsrk.
The command `laser check failure.lsrk` passes with zero diagnostics.
The command `laser verify failure.lsrk --lean` fails.

```
@export_abi
pub fn cp_reader_paint(store, properties: Slice[u32], count, kind, words, x: u32) -> u32:
	facets no_gc, fuel
	let props=properties.len/4
	for i in 0..<count:
		if kind!=0:
			for j in 0..<props:
				let p=4*j
			if words==0: continue
			if kind==3:
				if store.tail(x).len==0: return 1
				continue
	return 0
```

```
  failure.cp_reader_paint (function 0), declared on K line 2: Lean cutpoint check failed. Function not proved. See loops on K lines 5, 7.
  LEAN CERTIFY_FAILED (28.08 ms, 0/3 sites Lean-certified, fail-closed mask applied)
```

The loop checks the size of a tail after a nested search. I wanted
to keep the search next to its dispatch. Extracting the lookup and
single-source projection into K functions sufficed. No Rust fallback
was necessary.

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
plans are frame and web-fixture/routes/appearance. The existing
apple-appearance plan also gains three scroll styles and several
aggregate usage counts change. Stock and adapted candidates match
byte for byte. The different pinned ledger blocks rung 3.

## Product integration

No compiler capability blocks the five local implementations. The
Lean cutpoint reproducer in repro/failure.lsrk costs zero remaining
lines after the K helper split. The census gate affects all 2,014
lines at rung 3. Other writers still own the plan, style, parser,
window, session and turn operations called by the Rust overlay.
Building a wholly K product requires connecting those groups.

The first new adapter build caught a transform-origin mask conversion.

    error[E0308]: mismatched types
       --> engine/core-plan/src/paint.rs:171:13
        |             m,
        |             ^ expected `u32`, found `u8`

The equality record now widens the byte with m.into().

## Lead join

At aa1a78cb3 the old common schema extraction failed in
oracle/combined.py. The lead has since corrected the manifest
providers. The joined 17,401-line source from 74a884c05 with this
group's changes passes laser check with zero diagnostics. The parent
ledger lists the five coverage entries from this group once each.

## Audit follow-up

The reviewer hit an Apple linker failure with thin LTO from rustc
and an older system LLVM reader. The check now sets
CARGO_PROFILE_RELEASE_LTO=false, chooses the installed SDK via
xcrun when SDKROOT is unset and avoids Python 3.10-only zip syntax.
The independent rerun of 00c0d12a2 on macOS arm64 confirmed the
link fix, three-build replay and Wasm on compiler 9d7587d8. The
subsequent caller and choice regressions were run on Linux x86-64.

The first Wasm build after indexing payloads failed in test code.

    error: wasm32 Lean certify gate failed (2211/2814 sites Lean-certified)
    replay.test_cp_paint_retire (function 130), declared on K line 3032: Lean cutpoint check failed. Function not proved. See the loop on K line 3043.

The test used two iterations of the same retain call with four mutable
slices. I wanted to keep the loop. Writing out both calls and resetting
the result id before the second call verified and passed on Wasm.
The release implementation passed verification before and after the
test change. The mutable prefix limitation above still applies to
index and table capacity tests, which use distinct fixed arrays.
