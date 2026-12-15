# Account classification and envelopes

Port of `plan/src/collection/account.rs`, `plan/src/collection/paging.rs`
and `plan/src/units.rs`.

| Rust | K | Notes |
|---|---|---|
| `Plan::each_code` (generated) | `plan_each_code` | Pushes every Code cell (field tag 10), table by table in schema order, then field, then row. |
| `Units::each_unit` for `CollectionPlan` | `plan_units_each_unit` | The inner plan's ranges, then each write site's argument in `rows`. |
| `Plan::needs_account_classification` | `plan_needs_account_classification` | |
| `Plan::account_call` | `plan_account_call` | A string id, `PLAN_NONE`, or `PLAN_ACCOUNT_FAILED` for a plan outside its tables. |
| `Plan::resource_sources` | `plan_resource_sources` | Fills `dst` in resource order and returns 0, or `PLAN_ACCOUNT_FAILED`. An empty `dst` means no resource is scoped. |
| `ResourceSource` | `PlanResourceSource{kind, host_owned}` | Kinds 0 Ordinary, 1 Runner, 2 Account, 3 CredentialedFetch, 4 AccountDependent. |
| `AccountPartition`, `::keep_sealed`, `::validate` | `PlanAccountPartition`, `plan_account_keep_sealed`, `plan_account_partition_validate` | An AccountFetch refusal's `source` indexes the plan's data; the name indexes the envelope. |
| `CollectionPlan::from_plan_account` | `plan_collection_plan_from_plan_account` | `from_plan`'s inputs plus the partition. The origin goes to the caller's `origin` arena and the frame to `dst`. |
| `CollectionPlan::decode_account`, `::decode_with_account` | `plan_collection_plan_decode_account`, `..._decode_with_account` | Rust's `read` fn is `reader`: 0 decode_flat, 1 decode, 2 decode_served_extended, 3 decode_extended. `origin` receives the block the declaration's texts index. A refusal after the read releases what it stored. |
| `CollectionPlan::needs_account_classification`, `::classifications` | `plan_collection_plan_needs_account_classification`, `plan_collection_plan_classifications` | The answer is kept in the low two bits of `classification` (1 no, 2 yes); the bits above count computations. |
| `Paging`, `::new`, `::body_cursor` | `PlanPaging`, `plan_paging_new`, `plan_paging_body_cursor` | Texts index a caller text: the envelope after decoding, the caller's own text for encoding. |
| `Paging::validate`, `sends_from` | `plan_paging_validate`, `plan_paging_sends_from` | |
| `paging_query_param_ok`, `paging_query_collision` | `plan_paging_query_param_ok`, `plan_paging_query_collision` | Unicode White_Space and Cc are listed. Form decoding and from_utf8_lossy's maximal-prefix replacement are in K. |
| `CollectionPlan::from_plan_paged`, `::decode_paged`, `::decode_with_paging` | `plan_collection_plan_from_plan_paged`, `..._decode_paged`, `..._decode_with_paging` | `opened.paging` indexes the caller's `pagings` arena. `served` receives the served block. |

## Ownership

Every function only reads the decoded plan (`plan_codec_read`'s tables,
cells, data and spans, and the code slice). The dependency graph, its
edge lists, the frame stack and the marks are arenas the call owns and
drops. A failure leaves `dst` partly filled; the caller discards it.
Rust's recursion over regions is an explicit stack. Each loop sits in its
own helper (see LEAD-NOTES on Lean cutpoints).

Generated constants (digests, block orders [0, 1], policy and next-page
kinds) are written as K constants. envelopes/ generates the same values
for the Rust build; the replay compares frames byte for byte.

The `account-work` feature's AccountFrameWork counters are not ported.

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

`oracle/envelope.rs` records 1,041 Rust envelope results. For the
account fixture and apps/notebook-auth it opens the frame with every
reader and admission, 20 byte edits, and frames around plan edits (the
exactAccount resource renamed or reshaped, an account fetch). For
PRODUCTS, the served source of contract-lower's served_lowering tests,
it encodes and opens 40 pagings, 10 query names against 18 compiled URL
queries, plan edits (method, body, pointer, URL with fragments) and the
tests' single-reply uses, then byte edits of one paged frame. Each
success compares the plan image, name, policy, paging, every unit and
the cached classification; each failure compares the refusal or the
format error. The release build of `oracle/envelope_probe.lsrk` replays
every record (`oracle/drive.rs`), and one record per op and outcome
replays on the three arms. 50 seeded edits must each fail the replay.

No stock exact-plan test calls these functions; the evidence is the two
corpus oracles.
