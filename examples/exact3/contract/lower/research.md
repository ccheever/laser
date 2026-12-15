# Contract lowering port notes

## Identity and operand limits

The initial check replayed 101 Rust vectors as ten tests on all three
arms. Seven seeded changes failed their output tests. The three wasm
calls cover identity, the last local and refusal. Native compilation
imports ClOperand from the frozen declarations. The portable build joins
the same files because --target=wasm32 needs one module. No dependency
function has been reimplemented here. Vendor includes the K sources at
c1d03708 and base snapshot 002, with licenses where supplied.

The [12 raw pairs](oracle/bench.csv) measure one million calls via opaque
function pointers on each side, alternating first caller. Both sides
can fold the hash. K includes its checked ABI. On this shared x86-64
host K took 2.41–2.68 ms and Rust 1.34–1.61 ms. Checksums matched every
time. Both bodies use scalar locals and static bytes with zero heap
allocation. GNU time reported 1,536 KiB peak RSS for the combined process.
This measures call overhead and gives no integrated throughput or memory
comparison. Keep shipping Rust.

The Rust toolchain varies by working directory. Running the harness
compiler in scratch first gave E0514 (rustc 1.93.1 reading 1.100.1
artifacts). The driver runs rustc in the supplied Rust workspace now.

## Warning and error vectors

The diagnostic pass uses a borrowed text pool and nine-word descriptors.
K owns admission, output cursors, duplicate detection and all order
decisions. Searching earlier selected rows costs quadratic work for an
uncapped all-distinct list. The ordinary limit is 20. The Rust ABI still
needs to project borrowed strings and occurrence handles. The templates
passed to operand by each caller stay with that caller.

The first replay failed five groups, including
`slice.eq_at(0, len=6) out of bounds (slice len=5)` and
`slice.eq_at(166, len=37) out of bounds (slice len=186)`.
An explicit remaining-length check corrected the search. An escaped
newline in a mutation selector then failed the single-hit assertion.
Correcting the selector gave 25/25 replay groups and 25 refused mutations.
The portable checks include base text 002. Identity timing remains the
baseline. No time comparison for formatting or large error lists yet.

## Style names

The K vocabulary is stored in declaration order. A 512-slot read-only
index resolves the name by probing and comparing bytes. K owns lookup,
full target records, press validation and token search. The table uses
the bit numbers of StyleId at the pin. The kernel/style lane is absent
at this revision, so the 17 named mask constants in style_table.lsrk
locally represent the positions needed for applicability and press
checks. There is no substitute kernel function. All table bytes are
checked against the linked crate. No Rust source is read during K
compilation. The ABI projection can decode the two constant arrays
into Rust const references.

Lookup vectors include all 292 declarations, their provenance, ordered
IDs, misses and seeded insertions. Token tests cover priority, whole-word
boundaries, suppression inside URL arguments, the following URL's space,
case folding and author-defined names. Numeric comparisons include signed
zero, a subnormal, infinities and NaN. The first provenance mutation
selected five strings and failed the single-hit guard with
`AssertionError: css CSS Filter Effects 1`. Including the name filter
in the selector targets one entry. All 39 seeded mutations then failed
the checks. No full lowering or platform claims follow from these rows.

## Dependency refresh

At 4c2a6677 all eleven direct dependencies have at least some K source.
The snapshot includes the new contract/analyze, contract/types, kernel/style,
host/svg-file and forma files. The style snapshot has no public StyleId
mask constants. Keep the table's pinned mask bytes, cross-checked through
the Rust enum, until that interface lands. No transitive dependency is
joined twice. Separate plan subcrates have their own Cargo manifests and
are outside this snapshot.

## Integrated test path

The first scratch integration removed the four implementation bodies,
kept their original test suffixes and passed 205 default tests and the
three normally ignored operand_limits tests. The dependent
exact-engine-origin passed 177 default tests, including its doctest.
This is a dev dependency in engine/origin/Cargo.toml. The tests parse,
check and lower collection applications through contract-lower, including
the height and width rows in tests/support/mod.rs. No lowerer is linked
into a shipping origin engine.

The earlier exact-explore-engine run passed 20 library tests and failed
all six census tests. The stock reference reproduced all six via
`cargo test --offline --locked -p exact-explore-engine --test census`.
The failed assertions in four cases include a second or unexpected
`EnvViewport::resize_with_sample: missing step mapping or named exception`.
The remaining two report the parser error and the unmapped method directly.

```
a_durable_input_recorded_as_a_gap_is_refused
  census.rs:551:58 called Result::unwrap() on an Err value
  Error { message: "unexpected content, expected nothing", ... }
a_new_durable_input_requires_revisiting_the_gap
  census.rs:592:5 assertion left == right failed
a_synchronous_press_receiver_requires_revisiting_the_gap
  census.rs:468:5 assertion left == right failed
census_refuses_an_added_method_and_a_removed_mapping
  census.rs:505:5 assertion left == right failed
durable_gaps_match_the_engine_and_explorer_input_lists
  census.rs:569:5 assertion left == right failed
host_methods_have_exact_step_coverage
  census.rs:457:5 no-synchronous-press-receiver: EnvViewport::resize_with_sample: missing step mapping or named exception
test result: FAILED. 0 passed; 6 failed; 0 ignored; 0 measured; 0 filtered out
```

An additional `cargo test --offline --locked -p contract-difftest` failed
in its library. The fixture packages are unavailable in this checkout.
No package was installed and the tests were left intact.

```
observe_tests::a_module_read_is_a_host_fact_and_its_source_a_module
  observe_tests.rs:351:10 [contract-use-package] package @fixture/location is declared in an enclosing package.json but not installed
observe_tests::a_polled_module_answer_that_moves_is_outside
  observe_tests.rs:470:10 [contract-use-package] package @fixture/motion is declared in an enclosing package.json but not installed
observe_tests::an_unanswered_module_read_is_no_fact
  observe_tests.rs:445:10 [contract-use-package] package @fixture/location is declared in an enclosing package.json but not installed
suggest::precision_tests::caltrain_suggestions_survive_without_existing_property_suppression
  suggest_tests.rs:211:25 not suggested without existing block: caltrain: chooseScheme writes only none
  suggest_tests.rs:222:43 called Result::unwrap() on an Err value: Any { .. }
test result: FAILED. 91 passed; 4 failed; 10 ignored; 0 measured; 0 filtered out
```
