# Account classification

Port of `plan/src/collection/account.rs` (the plan-level half),
`plan/src/units.rs`, and later `plan/src/collection/paging.rs`.

| Rust | K | Notes |
|---|---|---|
| `Plan::each_code` (generated) | `plan_each_code` | Pushes every Code cell (field tag 10), table by table in schema order, then field, then row. |
| `Units::each_unit` for `CollectionPlan` | `plan_units_each_unit` | The inner plan's ranges, then each write site's argument in `rows`. |
| `Plan::needs_account_classification` | `plan_needs_account_classification` | |
| `Plan::account_call` | `plan_account_call` | A string id, `PLAN_NONE`, or `PLAN_ACCOUNT_FAILED` for a plan outside its tables. |
| `Plan::resource_sources` | `plan_resource_sources` | Fills `dst` in resource order and returns 0, or `PLAN_ACCOUNT_FAILED`. An empty `dst` means no resource is scoped. |
| `ResourceSource` | `PlanResourceSource{kind, host_owned}` | Kinds 0 Ordinary, 1 Runner, 2 Account, 3 CredentialedFetch, 4 AccountDependent. |

## Ownership

Every function only reads the decoded plan (`plan_codec_read`'s tables,
cells, data and spans, and the code slice). The dependency graph, its
edge lists, the frame stack and the marks are arenas the call owns and
drops. A failure leaves `dst` partly filled; the caller discards it.
Rust's recursion over regions is an explicit stack. Each loop sits in its
own helper (see LEAD-NOTES on Lean cutpoints).

## Check

`./check.sh` has Lean verify the code the public names reach and builds
`oracle/probe.lsrk` through the release certify gate. `oracle/corpus.rs`
links the exact_plan the pinned compiler links. It compiles every app
and the contract tests' account fixtures, and derives variants: a
resource's source renamed to exactAccount, a fetch header renamed to
Authorization or cookie, a Send's source renamed. It adds 11 synthetic
PlanBuilder plans for edges no app reaches (host, timer, sequence, then,
reply, refresh, placeholder, pages, frame, credentials, unasked). Rust's
three answers for each of the 112 plans are replayed in K on native-o3,
ASan/UBSan and the pilot. 27 seeded edits must each fail the replay.

No stock exact-plan test calls these functions; the evidence is the
corpus oracle.
