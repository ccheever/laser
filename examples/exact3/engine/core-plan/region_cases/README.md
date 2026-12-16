# Region, expression and evaluation cases

This group owns seven test paths in [the plan](../PLAN.md). They export
no production API. Rust keeps the test programs, fixtures and assertions.
The replay borrows the same inputs and calls the provider that owns each
operation. The table includes crate-visible helpers and the private Scope
implementation. A mapping identifies an intended call site. See coverage.csv
for the evidence actually obtained.

| Rust item | K boundary | State owner |
|---|---|---|
| src/tests.rs DYNAMIC | CpAdmitted and cp_run_resolve | The fixture supplies a link table. Admission selects capabilities and the session retains accepted loans. |
| src/tests.rs admit | cp_admitted_new, cp_admitted_answer | Rust inspection supplies findings. K selects admission requests and refusal. |
| src/tests.rs boot | cp_admitted_boot, CpSession | Session owns mounted state and releases its stores. Core publishes the view. |
| fixtures/row_slots.rs KINDS, VALUES, PLACES, SHAPES | Compiled row initializers, keys and plan tables at session mount | The Rust fixture owns the four axes and their order. |
| fixtures/row_slots.rs source | Compiled plan at admission, cp_mounted_member | Contract owns compilation. The mounted session holds the live row provider. |
| fixtures/row_slots.rs presses | Action requests to CpSession | The fixture supplies the count. The session accepts or discards each candidate. |
| fixtures/row_slots.rs cases | Ordered sequence of mounts and turns | Rust expands and names the Cartesian product. Each boot starts an independent session. |
| traps.rs Inputs executable, cut, slot, param, item | ce_drive scope requests | The fixture lends parameters and frames. The evaluator owns lowered instructions, work and traps. |

The oracle checks expression text through the linked reader, slot bits and
derive refusals through the session, and retained NaN payloads through
core-eval. A failed turn must leave the previous published values readable.
The region and unit cases include admission without boot. A boot-only
adapter cannot cover those calls.

Run `./check.sh` with the environment in [PORTING.md](../../../PORTING.md)
and RUST_TREE pointing to the pinned checkout. Run `./check.sh bench` for
paired measurements. Scaffolding starts at zero lines. No production
fragments enter the combined join from this group.

The first slice has 60 lines of Rust harness in oracle/division.rs and
no local Rust adapter. The K test calls cp_session_derive_turn, the
implementation of session operation 25. The session group owns the
transaction and both root rows.

The retained-number vector generator and timing harness share the 84
lines in oracle/nan.rs. The scalar rule is the lead's vendored evaluator
function ce_held_bits. The K batch wrapper only measures and tests that
provider. [Baseline pairs](baseline.tsv) use alternating order after
warmup. The first measured pair starts with K.
