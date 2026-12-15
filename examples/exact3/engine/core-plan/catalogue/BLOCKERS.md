# Core-plan catalogue blockers

## Reference integration

The unmodified reference at fa6a2bcc fails the admission census. The
pinned fixture begins with 81 apps and 101 plans. The reference tests
produce 83 and 103. The count of fixtures is 16 in both. The changed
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

## Group boundaries

The shared build at 9a723f226 stopped before compilation with
`ValueError: SC_NONE defined in both sites/vendor/schema/selected.lsrk and native/vendor/join0.lsrk`.
A diagnostic join excluding those two groups reported LSR0102 for
base_read_decimal, base_padded and PLAN_CODE_LAYOUT and LSR0107 for
two uses of the latter. The join with index, catalogue, bytecode,
clocks and session passed check with zero diagnostics. The other
manifests and shared build belong to their writers and the lead.

The K data snapshot is tied to the immutable schema and tables at
fa6a2bcc. It owns the pinned target selection, masks, constants, fields,
names and lookup rules. It does not parse a replacement schema and
generate Rust files or report new unknown schema fields. The build.rs
row is partial. Schema changes require new pinned data from the schema
and plan owners and a fresh oracle. The adapter formats K constants
and gives them to the Rust consumers in scratch.

## Friction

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
borrows.lsrk: K line 2: public record fields require a fixed-width integer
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
