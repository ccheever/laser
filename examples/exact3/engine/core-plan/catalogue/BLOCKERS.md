# Core-plan catalogue blockers

## Reference integration

The unmodified reference at fa6a2bcc fails the admission census. The
pinned fixture begins with 81 apps and 101 plans. The reference tests
produce 83 and 103. The count of fixtures is 16 in both. The two
additional apps are frame and web-fixture/routes/appearance. The
apple-appearance row now reports three missing scroll properties.
The gate compares complete candidate ledgers and keeps the original
assertion enabled. Updating reference expectations belongs upstream.

```text
test app_and_declared_fixture_plans ... FAILED
panicked at engine/core-plan/tests/census.rs:344:9:
census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
panicked at engine/core-plan/tests/census.rs:355:10:
error: test failed, to rerun pass `-p exact-core-plan --test census`
```

The first dependent chosen was exact-core-link. Its stock examples fail
to compile, so the gate uses exact-core-cost, another direct dependent.

```text
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-link/examples/../tests/fixtures/products/style.expr:1:1
  |
1 | exact_core_plan::Links {
  | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`
error: could not compile `exact-core-link` (example "product_style") due to 1 previous error
```

## Resolved group boundaries

The shared build at aa1a78cb3 lacked SC_NONE and sc_flag and supplied
two decimal readers. The lead resolved the conflicts. At 74a884c05
the unmodified join of all eleven landed groups including catalogue
passed laser check with zero diagnostics.

## Scope of the block

No missing K capability holds back implementation lines (0 of 819).
The remaining integration block affects the evidence rung for all six
paths. It reproduces without invoking any K. In the unmodified Exact3
tree, with a scratch output path, run the following command.

```sh
EXACT_CORE_PLAN_CENSUS_OUTPUT="$CARGO_TARGET_DIR/repro.tsv" \
  cargo test --offline --locked -p exact-core-plan --test census
```

Even the other fixtures (fields, images and native) begin at 80 apps
and 100 plans. The reference census walks real app directories
independently of target selection. Do not edit the tests or suppress
this failure. The direct dependent exact-core-cost can run normally.

The former schema-generation gap is resolved by admission.lsrk,
generator.lsrk and the base 006 JSON reader. File reads and Cargo's output remain host
operations. Changed kernel ids and new Plan field types require the
same coordinated schema and consumer changes as in the original build.

## Friction

The minimal compiler probes are [callback.lsrk](repro/callback.lsrk)
and [borrows.lsrk](repro/borrows.lsrk), both outside the runtime and
test joins. These are resolved limitations and hold back zero lines.

The Links::supports lookup and terminal::surface_fields_ok projector
are function arguments in Rust. A direct translation would lend a
typed function to K.

```text
pub fn dispatch(lookup: fn(u32) -> bool, key: u32) -> bool:
	return lookup(key)
```

```text
callback.lsrk: K line 1: [LSR0005] expected type; found `fn`
```

K returns a dispatch request instead. The caller performs that exact
operation and passes back the reply. The terminal request is observable
only when the argument and each counts allow projection. All selection
and acceptance decisions remain in K. The callback count is compared
with the reference.

Sources holds borrowed names in Rust. The desired representation is
one public record with a borrowed pool slice.

```text
pub record Key:
	name: Slice[u8]
```

```text
borrows.lsrk: K line 2: public record fields require a fixed-width integer, f32 or f64
```

Use a pair of u32 offsets and lengths into the inspection pool. Pass
the pool separately. K verifies each span and UTF-8 before any kind
is published. No Rust map remains.

The Pilot copies slice arguments and has a test step limit. A single
schema-wide test is expensive. The replay uses packed batches of
8 to 350 vectors with an index identifying the first mismatch.
A borrowed slice view across calls would simplify this test.

Adding eight SVG comparisons and the support count to the replay
dispatcher made the Wasm proof fail despite native replay passing.
The first reported downstream diagnostic was
`tests.test_cp_catalogue_target_0 (function 135), declared on K line 2100: Lean cutpoint check failed. Function not proved. Calls cp_catalogue_batch, whose cutpoint check also failed.`
I wanted to keep all operations in the dispatcher. Extracting the
target case as a separate K function now verifies with the same checks.
