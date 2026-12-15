# Web derives

This group implements the derives row of [the web plan](../PLAN.md).
The table specifies the target interface. [Coverage](coverage.csv) tracks
what actually runs. There are no external public Rust symbols in this group.

| Rust item in derive.rs | K counterpart | State owner |
|---|---|---|
| equality | web_derives_equality | Expressions owns the Equal helper |
| RUNTIME, runtime | WEB_DERIVES_RUNTIME, web_derive_emit | K owns the JS template and scope and journal edits |
| page_view, scalar_page_item, length_input | web_derives_view, web_derives_scalar_page, web_derives_length | K selects views and item kinds from plan projections and expression frames |
| resource_input | web_derives_resource | K selects the resource field |
| inputs, dependencies | web_derives_inputs, web_derives_dependencies | K owns traversal, field paths and sorted unique reads |
| BodyChecks, read_may_refuse | WebDerivesChecks, web_derives_read | Plan retains the per-body read and candidate results for its generation |
| call | web_derives_call | K constructs invocations and definitions. Plan retains definitions by authored id |
| validation | web_derives_validation | K owns rank lists, edit edges, helper requests and emitted validators |
| needs_transaction | web_derives_transaction | Plan retains the standalone decision |
| validator_disjoint_on_route, route_validators, validates | web_derives_disjoint, web_derives_validators, web_derives_validates | K selects roots against the current route's write set. Plan invalidates it on route change |
| string_checks, validation_candidate, scalar_may_refuse | web_derives_strings, web_derives_candidate, web_derives_scalar | K owns decisions from bytecode, guard and lowering facts |

| Rust item in leaf_updates.rs | K counterpart | State owner |
|---|---|---|
| flat_controls, slots, enabled | web_derives_flat, web_derives_leaves, web_derives_enabled | K filters writable slots by node, region and drawing reads. Plan retains the result |
| indices | web_derives_indices | K intersects reads with the cached selection and translates to resource order |
| turn, wire, runtime | web_leaf_updates_emit | K owns template selection, instrumentation, journaling and exact hook cardinality |

| Rust item in visit_writes.rs | K counterpart | State owner |
|---|---|---|
| Excluded, indices | WebDerivesExcluded, web_derives_excluded_indices | Plan retains the exclusion result including failure. K selects reached positions |
| first_sensitive_field | web_derives_first_sensitive | A separate expression probe provides possible strings. K classifies sites in declaration order |
| addresses | web_visit_writes | K owns the value graph, propagation, and ordered sinks. Address payloads provides event attachments |

All work is synchronous. Plan inputs and expression results are borrowed
for one call. K owns temporary storage, releases it on return, and transfers
a successful result once to the caller. Byte writers use the plan's i64
length convention. Discard scratch on refusal and retry with a larger
destination only for capacity. A trap discards the entire attempt.

Run `./check.sh` with the compiler and scratch environment in
[PORTING.md](../../PORTING.md) and RUST_TREE set to the reference root.
The baseline workload will alternate optimized Rust and K on the same
four combinations of scoped and journaled derive runtime emission. Compare
all bytes before sampling and record raw wall times and buffer sizes.

## Measurement protocol

Run `./check.sh bench` for three matched workloads. Each of nine rounds
alternates first position and adds a second Rust measurement as a noise
control. The primary statistic is the median paired K/Rust elapsed-time
ratio. Report the whole observed range. Check results before sampling.
Include output allocation, ABI crossings and result conversion. Exclude
input generation and compilation. The workloads are 10,000 runtime
emissions across the four configurations, 256 leaf helper emissions
across 64 flag settings and 10,000 closures of a two-store slot chain.
Keep both implementations experimental pending integrated publication
timings and memory evidence. An interval crossing one is inconclusive.
