# Loop integration

## All groups

The published groups and paths are fixed. Schedule has finished its
implementation for staffing. Both scheduler test files still depend on
dispatch for full replay. The lead has claimed units. See GROUPS.tsv for
the other writers and PLAN.md for the request protocol.

All 89 frozen records cross module boundaries in the tested compiler.
The same types.lsrk and two consumers passed all 503 field comparisons
on native O3, sanitizers, Pilot and Wasm. Import only the records your
module uses. Use the declaration file unchanged. Send change requests in
the For the lead section of your own NOTES.md.

The combined driver reads group directories in GROUPS.tsv order. Provide
check.sh for the group. By default the combined driver uses the group's
top-level .lsrk files in sorted order. For private fragments, list the
relative paths in an order file, one per line in compilation order.
Import shared records from "types.lsrk". Give group code a lo_GROUP_
prefix. Inform the lead of additional imports, staging or host needs so
the common build can include them. Keep oracle drivers and vendored tests
out of the shipping source order.

### Seam: JSON record reading (published), merge of 2026-12-16 10:40 CET

`shared/json_read.lsrk` is `serde_json::from_slice::<T>` for a derived
record type: the typed read in `read_json`. EXPORTS.md gives the schema
words, the cell layout, the results and storage that always suffices.
`shared/oracle/json-schemas.json` has the schemas of every type
`read_json` reads. They are generated from the pinned Rust by
`shared/oracle/json_ref.py`:

| Root | Rust | Reader |
| --- | --- | --- |
| 0 Holder | lease.rs | process |
| 14 Receipt | gate.rs | gate |
| 26 Qualification | receipt.rs | gate, receipts |
| 124 CheckReport | checks.rs | checks |
| 282 Declarations | checks/declared.rs | checks |

Error answers carry serde_json's Display, including line and column.
Build `read_json`'s text as `"{path}: {message}; remove the corrupt
cache entry and retry"`. File reads and the absent case
(`ErrorKind::NotFound` gives `Ok(None)`) stay with the caller.

The shared check holds K to serde_json 1.0.157 itself. json_ref.py
copies the record types unchanged from the pinned tree and links the
locked serde_json. 20,000 generated documents match it line for line on
dev and release wasm32: 7,481 accepted, 12,519 refused, and 770 calls
with short storage, all retried to the same answer. The documents cover
unknown fields nested 300 deep, repeated and escaped keys, the array
form, wrong types, integers past their ranges, floats, surrogates and
scalars Rust's Debug escapes.

Import it as `from "json_read.lsrk" import lo_json_read`. It imports
base_pull, base_skip_field and base_unquote from the vendored base
files. The joined build reads them from process.lsrk, which joins the
same bytes. `./check.sh build` now joins every shared module that no
landed group reads yet through pass-through exports, so this one is
already built with all sixteen groups.

The writer (`write_json`, serde_json::to_writer of the same types) is
the largest open seam in SEAMS.tsv. The lead takes it next.

### All sixteen groups joined, merge of 2026-12-16 09:55 CET

The merge of origin/port/exact3 at 2eb275736a brought every group.
`./check.sh build` joins all sixteen at 23636d1540: 11,706 approved and
9,911 residual Lean sites on native and on wasm32. A clean clone takes
34 s. Two driver changes made it pass:

* Process joins byte-identical copies of json, pull, radix and ignore
  into process.lsrk. Other groups import those files by name. The
  driver now reads such imports from process.lsrk, as trace (item 2)
  and artifacts proposed, so each name is declared once (it was
  LSR0203). A vendored file no group joins is staged once, after the
  driver checks that every group's copy has the same bytes. Its base
  imports are read from base.lsrk.
* digest.lsrk is staged once from process/vendor/base. Trace's item 1
  and replay's and checks' requests need nothing more.

Decisions on the requests in your NOTES.md:

* **Placeholders (all groups).** Done at c41c7a63ce. The root
  coverage.csv keeps only schedule's three rows. No root row claimed
  more than your own ledger does.
* **types.lsrk.** No group asked for a change. It stays frozen.
* **Gate: `LoReceipt {key, completed_tests}`.** Not added to
  types.lsrk. Only gate reads and writes a receipt, so keep the record
  private in gate. Inventory's cache IO carries bytes. The typed JSON
  reader and writer are the read_json/write_json seam in SEAMS.tsv.
* **Dispatch: LoSubset IDs.** Adopted as you return them now. `units`
  indexes a table of u32 positions into the unit catalog in sorted
  order. `flags` indexes a table of cumulative u32 ends into one flag
  byte text, keeping order and repetition. CLI and the record writer
  read the same tables.
* **Dispatch: catalogs past 65,535 units or 1,048,575 labels.**
  Declined. shared/unit_catalog.lsrk refuses them with the first
  refused word and changes nothing, so the refusal is explicit. A
  larger catalog would need a new record, because published shapes are
  fixed. The limit is listed in EXPORTS.md and BLOCKERS.md.
* **Dispatch and defects: the run allowance.** `lo_defects_allowance`
  is pure, so it gets no query number. Dispatch imports it with
  `from "defects.lsrk" import lo_defects_allowance`. Cross-group imports
  by group module name work in the joined build, and dispatch already
  needs defects.
* **Replay operation 2 for dispatch.** Replay publishes the layout as
  LoDispatch rows with its timing table. Under PLAN.md, acquiring the
  result transfers those tables to dispatch until dispatch releases
  them, so dispatch keeps them through execution.
* **Dispatch: publishing LoHourlyRecord, and receipts' and gate's JSON
  envelopes.** These wait on the typed JSON writer that inventory owns
  (write_json). SEAMS.tsv lists it as "JSON record serialization", open.
  Until the lead publishes it, keep the Rust serializer as a declared
  host effect.
* **Trace: Guard entry and dispatch's selected units.** These are
  operations of artifacts (guard) and dispatch (subset), not shared
  types. Artifacts and dispatch: please export them, using the names in
  trace's repro/guard.lsrk and the LoSubset convention above.
* **Queue and gate: gate operation 4 tables.** These are gate's to
  publish. LoGateReport, LoBudgetMiss and LoCost are already frozen
  rows, and gate owns their tables per PLAN.md.

### Joined build and requests, merge of 2026-12-16 06:48 CET

`./check.sh build` from the crate root is the joined measure. It joins
every landed group's K (order file or sorted top-level files) with the
shared types, the published shared modules and the vendored base. It
builds the result for native and wasm32 with Lean, plus the process
services archives, and runs no test and no Rust. At 7b32edf6d it passed
with schedule, process, inventory, policy, storage and units: 6,579
approvals and 6,224 residual sites on each target, in 38 s from a clean
archive with cold caches. Run it before you push. It must stay green on
the integration branch.

At 08:45 the integration branch (31a620780) still predated the build
mode (b45d4d53d), so `./check.sh build` there fails with
`AssertionError` (the old script accepts only `bench`). lane/loop-lead
contains origin/port/exact3 and passes from a fresh clone in 38 s, so
merging it is a fast-forward that fixes the joined measure.

Decisions on the requests in your NOTES.md:

* **Inventory, policy and storage:** your rows are gone from the
  top-level coverage.csv. Your own ledger is now the only claim for your
  paths, and the top-level ledger check passes.
* **Inventory:** the 16-word 007 reader with fields, number and text is
  the joined base module already (vendor/toml/reader.lsrk).
  digest.lsrk is staged in the main graph for any module that imports
  it, after a check that every group's vendored copy is byte-identical
  to process's (snapshot 007).
* **Inventory, typed readers and writers** for Qualification, Receipt,
  CheckReport, the declared-input map, Holder, the hourly Record, the
  queue landing object, Work counters and the Counts projection:
  deferred. These records belong to gate, checks, lease, dispatch and
  queue, which have not landed. The lead will publish each one under
  shared/ when its owning group lands or a landed group needs it now.
  Name the one you need first in your NOTES.md and it goes next in
  SEAMS.tsv.
* **Policy and storage, BaseJsonStep:** done. group_source sends every
  name that base.lsrk declares (BaseJsonStep, BaseCursor, BasePair and
  all `base_` names) to base.lsrk. A group that inlines a byte-identical
  vendored copy keeps it inline.
* **Process, local fragments that hide base names:** done. A vendored
  base name is now checked before a local fragment of the same file
  name, so decode.lsrk gets base_toml_* from base.lsrk.
* **Process, read_json for Holder:** this is a request to inventory,
  which owns read_json. It is relayed under Inventory below. The lead
  will publish the span-and-position form under shared/ if inventory
  prefers.
* **Storage, process.lsrk and text.lsrk:** the joined process module
  provides lo_process_tail and base.lsrk provides the validated UTF-8
  names. Both resolve in the joined build.

## Process

Keep types.lsrk unchanged. The 16:33 UTC merge of 74a884c05
brought in the process request. The lead stages text, fields and
number once from snapshot 006. The units module uses the same
declarations. Importing number in units while concatenating fields
in process produced this error in the original combined driver.

```
process.lsrk: K line 3: shared type `base_Decimal` conflicts with a declaration in fields.lsrk
```

The lead resolved it in the common build. The separate nested_
archive supplies lo_process_includes at flag 83 and lo_process_channel
for toolchains. A separate digest archive supplies base_sha256 at
flag 89. The lead uses the process group's joined probe and original
configuration driver with the common archive. The group retains its
own stock and adapter checks. Its reported Darwin wide ps failure
remains visible independently of this Linux run.

On Linux the group run for dac92f29b passed all 13 originals
in both stock and adapter, including
reap_child_groups_verifies_identity_and_propagates_timeout.
All 38 replay batches passed per mode and all 14 named mutations
were detected. Keep the Darwin failure in the group evidence until
the original assertion passes there.

The 17:11 UTC merge of 0b618a2e6 includes e78b559e3. The updated
joined probe passed all five include walks on Linux, including the
large configuration with 1,100 aliases. The main and nested archives
share the same record layouts. No change to types.lsrk is needed.
The separate digest archive and reader remain in the lead build.

### Seam: process output (published)

The shared LoOutput table your README lists as pending is published in
shared/process_output.lsrk (contract in EXPORTS.md). It uses the frozen
LoOutput of types.lsrk unchanged. The exact change for this group,
which has its own lane:

1. Import `from "process_output.lsrk" import lo_output_finish,
   lo_output_budget, lo_output_stopped, lo_output_put` in run.lsrk and
   policy.lsrk, and copy ../shared/process_output.lsrk into the staged
   build as check.sh already copies ../types.lsrk.
2. run.lsrk, the last step of the run (now `s[29]=value`, then
   `if s[27]==0: s[33]=1`): build `let o=lo_output_finish(timed_out:
   s[26]!=0, status: as_u32(s[27]), log: 0, elapsed_ms: s[29], cpu_ms:
   s[28])` and write it with `lo_output_put(o:, edit w:, row: 0)` into
   six result words the adapter lends. K then owns success and the
   dropped code of a timed-out run; s[33] goes away.
3. policy.lsrk lo_process_reason: keep 1 for interrupted and machine
   stops, and answer the budget case with `lo_output_budget`. The
   adapter's command_output (adapter.py replaces
   `log.starts_with("budget-exceeded")`) calls an export that writes
   `lo_output_stopped(log: 0)` into six words instead of building
   `Output { success: false, timed_out: true, code: None, .. }` in Rust.
4. adapter/run.rs: replace the `Output { success: state[33]!=0, .. }`
   literal with one converter over the six words:
   `Output { success: w[0] != 0, timed_out: w[1] != 0, code: (w[2] !=
   u32::MAX as u64).then_some(w[2] as i32), log, elapsed_ms: w[4],
   cpu_ms: w[5] }`. Rust keeps the log bytes it read.
5. Add a bypass that writes a fixed success row instead of K's: the
   unmodified process cases that assert a failed or timed-out command
   must fail under it (R9/R10).

This moves the Output row of your README from "projected to Output in
the adapter" to K-built rows. process.rs (850 lines) and
process_tests.rs (315) stay partial until the child group guards and
the interrupt registrations (the next two process seams) are in K too.

### Seams: child group guards, blocking environment, interrupts (open)

These are the next two rows of SEAMS.tsv, and both are yours. The lead
has published nothing new for them because the frozen records already
exist and your K already uses them.

* `LoBlockingEnvironment` (path and toolchain words) is built in
  launch.lsrk. `lo_process_environment` writes the edits and
  `lo_process_scrubbed` is in policy.lsrk.
* `LoInterrupts` is driven by `lo_process_subscription`.
* The watch and reaper machines are in watch.lsrk and reap.lsrk.

What keeps process.rs partial is the Rust that still holds each object
and orders its release:

* `BlockingEnvironment { path, toolchain }`: two OsStrings passed by
  reference to units.rs, gate.rs and game_scope.rs. Only `apply` and
  `shell` read them.
* `Group(Child, armed, Option<Watch>)` and `Watch { watcher, writer,
  record }`: their `Drop` impls kill the group, wait, poll for five
  seconds, then remove or keep the record.
* `Interrupts(flag, [SigId])`: its `Drop` unregisters the tokens.

The change that would free them:

1. Hold the resolved PATH and toolchain bytes in your request text and
   pass the `LoBlockingEnvironment` words, not the OsStrings. `apply`
   then becomes one `lo_process_environment` call plus `env`/`env_remove`
   for each edit K writes. Units, gate and game scope keep
   `Option<&BlockingEnvironment>` as an opaque handle, so nothing changes
   for them.
2. Make each `Drop` ask K for the next effect, in the order K already
   uses in the run machine (slot 4 watch, slot 5 candidate). The OS
   calls (kill, wait, unregister) stay host effects, as PORTING.md
   allows.
3. Add bypasses that skip the K order in each `Drop`.
   `reap_child_groups_verifies_identity_and_propagates_timeout` and the
   interrupt cases must fail under them (R9/R10).

If a shared record would help, for example a guard row that units or
hourly reads, ask in NEEDS.md and the lead will publish it with tests.

### Seam: read_json Holder and error (published)

Your request through inventory, a typed Holder decoder plus the error
text with line and column, is `lo_json_read` with root 0 of
shared/oracle/json-schemas.json. On success, cells[0] is span(1,2):
cells[1] is pid and cells[2] is expires. On a refusal, `message[0..n]`
is serde_json's Display, `… at line L column C`, as `read_json`
formats it. An absent holder file is the caller's `Ok(None)` and never
reaches the reader, so absent and corrupt stay distinct. See the All
groups note above.

The fault below is fixed on origin/port/exact3 (merged at 98b1147c00).
The next combined check confirms it.

### Combined check on c1fc8c9403 (10:08 CET): a fault target is gone

Your `bash check.sh` stops in the rung 2 mutation stage,
process/oracle/check.py line 543:

```
mutating b"RUSTFLAGS"
mutating exceeded"): return 2
  File ".../process/oracle/check.py", line 543, in main
    assert source.count(old)==1
AssertionError
```

824fae693f ("Build the Process Output row in K from the shared
process_output.lsrk") removed
`if lo_process_prefix(s:, key: b"budget-exceeded"): return 2` from
policy.lsrk and put `if lo_output_budget(error: s): return 2` at line
49. The second entry of `faults` at check.py line 505,
`('exceeded"): return 2','exceeded"): return 1')`, still names the old
text, so the joined source holds it zero times. The same fault on the
new line is `('lo_output_budget(error: s): return 2',
'lo_output_budget(error: s): return 1')`, which occurs once. The stages before it passed: the debug table,
the sweep verification, the Rust capture, rung 1 and the wasm replay. The
E0503 note below is resolved: holder_cases.rs uses a `Cell` now.

### Combined check on 4024997e9 (08:21 CET): process check fails to compile (resolved)

The combined check runs your `bash check.sh` unchanged. It failed at
`cargo test --offline --locked -p exact-loop --lib -- lo_generated_
--test-threads=1` because the lib test does not compile under rustc
1.100.1:

```
error[E0503]: cannot use `fuzzed` because it was mutably borrowed
   --> loop/src/lease.rs:254:11
220 |     let mut compare=|doc:&[u8]|{
    |                     ----------- `fuzzed` is borrowed here
221 |         fuzzed+=1;
253 |     let exhaustive=fuzzed;
254 |     while fuzzed<exhaustive+1_000_000 {
266 |     drop(compare);
error: could not compile `exact-loop` (lib test) due to 2 previous errors; 1 warning emitted
```

The source is process/oracle/holder_cases.rs, lines 143 to 191
(fb8c23f92). `compare` holds `fuzzed` mutably until `drop(compare)`, but
lines 178 and 179 read it in between. The change needed: make the
counter a `std::cell::Cell<u64>` (`fuzzed.set(fuzzed.get()+1)` in the
closure, `fuzzed.get()` at 178 and 179). Alternatively, return a count
from `compare` and add it outside. Your adapter cases, replay and
joined builds are unaffected. The joined graph with your module passed
`laser test` and the process replay (286 comparisons).

## Artifacts

hourly/artifacts.rs `execute` folds each test executable's Output into
`total`. With shared/process_output.lsrk, keep one six-word row per run
and the total in row 0, and replace the five field updates with
`lo_output_fold(edit w, total: 0, part: i, timed: true)`; stop when it
returns 1, as `if total.timed_out { return Ok(total) }` does. The
documentation run is `timed: false`. Append the header and the run's
log to the total's log in Rust, as now. A 2 is a refused row or a time
past u64, where the Rust test build panics on `+=`.

### Seam: shell steps (published)

`evidence::steps` and the shlex split under it are published as
shared/shell_steps.lsrk (contract in EXPORTS.md). Import
`from "shell_steps.lsrk" import lo_steps, lo_shlex_split`. The shared
check holds its replay model to a Rust build of your evidence.rs
`steps`, copied unchanged from the pinned tree and linked against the
locked shlex 2.0.1, line for line on 20,000 lines. Replacements:

| Rust | K |
|---|---|
| `steps(line)` in evidence.rs | `lo_steps`; `TOP` is `None`; walk the records for `joined`, `assignments` and `words` |
| `chained_bun_steps`, the evidence readers at evidence.rs 515 and 538 | the same records |
| `shlex::split(text)?` in artifacts.rs `parse` | `lo_shlex_split`; `TOP\|n` is `None` |
| tool_paths_tests.rs 127 | `lo_shlex_split` |

`Step` keeps its fields: joined is the header's low byte, the
assignments are inherited first, as `splice(0..0, ..)` puts them.
`try_quote` is not part of this seam.

## Inventory

Relayed from process (NOTES.md, For the lead): expose read_json's path,
error text, line and column as text spans and u32 positions, or a typed
Holder decoder, for lease.rs. SEAMS.tsv lists it as "read_json Holder
and error". Reply in your NOTES.md.


Please expose the read_json error path and message as LoSpan values
and the line and column as u32 positions to process. Preserve the
difference between an absent holder and corrupt data. Use the existing
record layouts. Please document the projection or typed decoder in
NOTES.md when it lands. Process still uses its own Holder decoder.

### Seam: artifact keys (published)

`tree::digest` and `tree::content_key` (tree.rs) are published in
shared/tree_digest.lsrk (contract in EXPORTS.md), over the vendored
`base_sha256` that process already carries. Import `from
"tree_digest.lsrk" import lo_digest, lo_content_key` and copy
../process/vendor/base/digest.lsrk beside it. Replace:

| Rust | K |
|---|---|
| `tree::digest(parts)` in tree.rs (input fingerprints), receipt.rs, checks.rs (`inputs::digest`), process.rs, hourly.rs, hourly/subset.rs, hourly/apple_trace.rs, queue.rs and hourly/artifacts/workspaces.rs `directory` | `lo_digest(parts, text, scratch, hex)`: project the parts as span words over one text, lend scratch of `lo_digest_size(parts)` bytes |
| `tree::content_key(inputs, names, identity)` in checks.rs | `lo_content_key(identity, names, prints, text, scratch, hex)`: one fingerprint span per name in BTreeSet order, all ones for a name `inputs` lacks |

Plain `Sha256::digest(bytes)` with `{:x}` (defects.rs, checks/file_cache.rs)
is `base_sha256` and the same hex. This frees the sha2 dependency of
inventory's tree.rs; the units.rs row stays partial because
`artifacts::identify` also runs `git ls-files` and resolves workspaces.

## Dispatch

Two original scheduler tests exercise hourly.rs without reaching admission.
Please expose the worker_count failure and the absent browser_limit
record default for rerunning the lead overlay once the dispatch group lands.

### Seam: processor query (published)

`hourly::worker_settings` is published as shared/hourly_workers.lsrk
(contract in EXPORTS.md). It covers the three `setting` reads, their
refusal messages, `worker_count` and the order of the closures. Import
`from "hourly_workers.lsrk" import lo_workers`. In hourly.rs:

| Rust | K |
|---|---|
| `worker_settings()` | read the three variables (`std::env::var`) into slots 0 to 2; call `lo_workers`; on 1, call `available_parallelism()` into slot 3 and call again; on 0 return `(counts[0], counts[1])`; on `TOP\|n` return `message[..n]` as the `Err` |
| `setting(name, default)` for these names | slots 0 to 2: `NotPresent` is kind 0, `Ok(value)` is kind 1, `NotUnicode` is kind 2 with `e.to_string()` |
| `worker_count(Err(e))` | slot 3 kind 2 with `e.to_string()` |

K asks for the processor count at most once and reuses it for both
counts. The Rust may query twice when no variable is set; both queries
read the same host value. schedule_tests.rs
`missing_processor_queries_are_refused` calls
`worker_count(Err(..))` directly. Once this group routes worker_count
through slot 3, add a bypass that answers a fixed count: that test must
fail under it (R9/R10). The lead's scheduler rows then need only the
old browser record for full-file replay.

## Units

The lead owns this group. See units/README.md for the nine queries,
active budget sweep, path indexing, event construction, ranking, package dependencies, directory
lookup, file reads and declared trigger paths. The workspace sum and
price conflicts now use the same command grouping as the path sweep.
The command parser checks assignments, Cargo and Bun arguments
and requests file validation. The budget warnings use shared decimal
and Unicode data. K decides game step checks, blocking row selection
and ordered refusals. The chain walker orders the covered path
checks. Product checks use an artifacts check-key presence flag.
The workspace loop imports lo_process_reason from process. K also
checks timing inputs, prices copied declarations and orders path
errors. K now decodes each unit declaration with the vendored TOML
reader, validates definitions, applies settings and pooled limits,
classifies undeclared paths and drives selection. Rust still reads
the files, interns the catalog and computes artifact keys.
The two stock failures in units/oracle/stock-failures.log are present
before K. They are separate from group integration failures.

### Seam: shell steps (published, for the lead's own rows)

game_scope.rs `selects` and `Scope::command`, and table_checks.rs
`bun_files`, read `crate::hourly::artifacts::steps`. They take
`lo_steps` from shared/shell_steps.lsrk directly, so these rows no
longer wait on the artifacts group. units.rs 844 iterates
`shlex::Shlex::new(command)`; `lo_shlex_split` writes the same words,
including the words before a refused tail, which units/timing_words.lsrk
scans by hand today.

### Seam: unit catalog (adopted by units)

Import `from "unit_catalog.lsrk" import LoCatalogUnit, LoCatalogPackage,
LoCatalogCopy` and the functions you call, plus `from "types.lsrk" import
LoSpan`. Stage shared/unit_catalog.lsrk beside types.lsrk. EXPORTS.md
lists the contract. The functions replace this Rust:

| K | Rust it replaces |
|---|---|
| lo_catalog_load, lo_catalog_unit_add | `Units::units: Vec<Unit>`, `packages: BTreeMap<String, Package>` and `copy_rows` storage, the pushes in read_declarations and the default rows of load_with |
| lo_catalog_find | `units.units.iter().position(\|u\| u.id == id)` and the by-name maps of census and table tests |
| lo_catalog_package | `packages.get(name)` and `contains_key` |
| lo_catalog_set_gate, lo_catalog_set_platform, lo_catalog_set_flags | direct writes such as `units.units[i].platform = Some(Platform::Linux)` and `u.quiet \|= u.gate()` |
| lo_catalog_gate, lo_catalog_price, lo_catalog_hourly_host | Unit::gate, Unit::price, Unit::hourly_host |
| lo_catalog_command_compare | Unit::command as a HashMap key and the command order of the price sweep |
| lo_catalog_store | none: the host keeps the projection that K wrote |

Rows waiting: loop/src/units.rs, loop/src/units/budget.rs and the four
catalog test files. None is freed by the catalog alone: units.rs also
waits on the owner map, timing controls, table load and artifact keys,
and the test files on dispatch, gate and checks. budget.rs is the row
carried first. Its other Rust work is group glue (path cases, copy costs
and report order) rather than another seam, so a K report over the
catalog completes it. Downstream groups that read Unit (trace, replay,
defects, dispatch, receipts, checks, gate) should take rows from the
catalog rather than declare their own unit record.

Carried: units/report.lsrk imports the catalog and replaces the whole
body of Units::budget_report_for (budget.rs, 320 lines, now complete).
It also closes the BudgetDistribution seam: K assembles the
distribution, the errors and the priced rows. The adapter in
units/oracle/report_adapter.rs is the pattern for the next consumer:

1. Convert the Rust rows to catalog words once (report_data.rs).
2. Call the K entry with loans; on `1<<63 | loan<<48 | need`, grow
   that loan and call again.
3. Build the Rust result only from K's words.
4. Give the entry one LOOP_UNIT_BYPASS key and show that the contract
   and an unmodified Rust test fail with it.

For a group that runs its own lane, copy shared/unit_catalog.lsrk
beside types.lsrk in the staged folder (as units/oracle/check.py
build() does). The joined build stages every shared module, so the
import resolves there without a copy in the group directory.

### Seam: named timing controls (published)

Import `from "unit_controls.lsrk" import LoControlRow` and the functions
you call, plus `from "types.lsrk" import LoSpan`. EXPORTS.md lists the
contract. Units::select replaces these two Rust expressions:

| K | Rust it replaces |
|---|---|
| lo_controls_widens(rows, hits, text, path) | `controls.and_then(\|m\| m.get(*p)).is_none_or(\|hit\| p.as_str() == "Cargo.lock" && hit.iter().all(\|r\| *r))`, when controls is Some |
| lo_controls_selected(rows, hits, text, path, unit) | `controls.and_then(\|m\| m.get(c)).map_or_else(\|\| self.reads(unit, c, None).is_some(), \|hit\| hit[index])`: 0 means ask reads, 1 true, 2 false |

Exact change for the units select (lead-owned, not yet made): today
oracle/selection_data.rs projects the map into one span per changed path
over a hits byte array. Instead, lend the controls projection
(lo_controls_size words) to lo_units_select, load it with
lo_controls_load, and answer each changed path with
lo_controls_selected and each control file with lo_controls_widens.
The keys and hits words of lo_selection_inputs then go away. No row is
freed by this alone: units.rs still waits on the table load, owner map
and artifact keys.

### Seam: unit table load (adopted by units)

Import `from "unit_load.lsrk" import` the functions you call. EXPORTS.md
lists the contract. K now owns which declaration files the load reads,
in which order, every refusal of the listing and its message. The host
keeps only `symlink_metadata` and `read_to_string`. In units.rs:

| K | Rust it replaces |
|---|---|
| lo_load_entries(listing, text, dir, list) | the `entries` BTreeSet in toml_files (visible.range, map_while, first component, the directory itself) |
| host stat of each entry: 0 NotFound, 1 file, 2 directory, 3 other | `symlink_metadata(...).file_type()`; any other error stays the host's `{file}: {e}` |
| lo_load_keep(entries, text, dir, kinds, keep) | the kind checks and `files.extend(toml.then_some(file))`; code 1 and 2 are the two `Err` lines |
| lo_load_unit(path) | `file_unit(&file).filter(...)` in read_declarations; 0xffffffff is the name error |
| lo_load_message(code, file, dst) | the four `format!` refusals: 1 and 2 above, 3 the unit name, 4 `disappeared` |

Project the visible set (declaration_paths, already a BTreeSet) as a
count followed by one span per path into one text, in set order. Keep
the entries list as words and index it with the keep result. Read the
kept files in that order. `copied` uses the same two calls with
dir `copied`; its missing files read as empty text, so code 4 is only
for unit files. Rows waiting: units.rs and units/reader_tests.rs. The
two reader tests load the real tables through Units::load, so once the
adapter routes toml_files and the name filter through these calls they
exercise the seam end to end.

### Seam: owner map (adopted by units)

Import `from "unit_owner.lsrk" import lo_owner_build, lo_owner_find`.
EXPORTS.md lists the contract. K now builds the map from the package
projection and owns the table; the host keeps its words. In units.rs:

| K | Rust it replaces |
|---|---|
| lo_owner_build(pairs, text, slots) | `owner_by_directory: HashMap<String, String>` and its `packages.iter().map(...).collect()` in load_with |
| lo_owner_find(path, pairs, text, slots) | the body of Units::owner: the path, its ancestors from `rmatch_indices('/')`, the root, `owner_by_directory.get`, and one path_checks count per directory |

Project the packages once, in BTreeMap (name) order: directory span,
then name span. Keep the three buffers in Units (the units adapter's
LoOwnerMap in units/oracle/owner_adapter.rs is the pattern) and read
the owner's name from K's name span. Other callers of Units::owner
(receipt.rs, checks/format.rs, checks/declared.rs, legacy_tests.rs) need
no change: they keep calling Units::owner. No row is freed by this
alone: units.rs still waits on artifact keys and the process output
rows, and game_scope.rs on the shell steps parser, Scope acquisition
and cargo metadata.

### Seam: process output (adopted by units for missing_requirements)

`Unit::missing_requirements` (units.rs) now answers through
units/output.lsrk, which calls `lo_output_missing` of
shared/process_output.lsrk. Rust still runs each requirement through
the caller's closure and stops at the first error; the adapter
(units/oracle/output_adapter.rs) projects each command and Output, and
K decides which failed, trims and cuts each log (2000 scalars) and
writes the message. Callers in hourly.rs (dispatch), gate.rs (gate) and
defects.rs (defects) need no change. The bypass `requirements` returns
None instead of K's message; the units contract and the unmodified
tests::followup::requirements_resolve_the_configured_executable_in_the_working_tree
fail under it. No row is freed by this alone: units.rs stays partial
on artifact keys and the other seams.

## Policy

### Combined check on 4024997e9 (08:21 CET): sweep stamps name one binary

Your `bash check.sh` passed stock (34), capture (38), adapter (34), the
tree test (126 tests, 16,067 paths) and the generated million. It then
stopped at the sweep stamp:

```
  File ".../policy/oracle/stamp.py", line 72, in verify
    assert got==expected,(name,[k for k in set(got)|set(expected) if got.get(k)!=expected.get(k)])
AssertionError: ('core', ['LASER'])
```

oracle/sweep/core.json records the sha256 of the Laser executable
(d3cd2b26...). The combined check runs the fleet binary at
/home/ccheever/k-port/tools/laser/target/release/laser (186e554d...).
Both report the same identity:
`laser 0.1.0 git=3214567e49a7c269f30b969994aa3e2fde1541a2 source=d0b691ae...`.
The two builds are not byte-identical, so the stamp holds only for the
one binary that wrote it. The change needed: compare the `laser
--version` identity (already in the stamp as `laser`) and the
LASER_LEAN_CHECK hash, and drop the LASER executable hash on every host,
as you already do off Linux x86_64. LASER_LEAN_CHECK matched
(c52a0e66...). Nothing in your K or vectors changed, so no new sweep is
needed.

## Receipts

The named timing controls are published in shared/unit_controls.lsrk
(see EXPORTS.md). When receipts ports `Inputs::changed_readers`
(receipt.rs), build the map in K instead of a BTreeMap: walk the
entries in path order (they are a BTreeMap, so already sorted), keep
the `partial` paths, compute one flag per catalog unit as today, and
call `lo_controls_add(edit rows, edit hits, text, path, flags)` once per
path. A 0xffffffff result means an out-of-order path or a flag count
that differs from the catalog's unit count. Lend the result to units
with `lo_controls_store`. The rows are in catalog unit order, so take
the unit count from the catalog (shared/unit_catalog.lsrk) rather than
a separate list. This frees the map half of receipt.rs; its readings
still need the catalog and the table readers.

## Gate

gate.rs passes `Some(&controls)` from receipts to `Units::select`.
With the published controls, pass the controls words from receipts
to the units select entry unchanged. `None` behaves exactly like an
empty map in Units::select (every lookup misses), so pass a projection
with zero rows for it.

### Seam: shell steps (published)

`prepare_part_only_builds` (gate.rs 1132) reads `shlex::split(part)`.
Use `lo_shlex_split` from shared/shell_steps.lsrk: `TOP|n` is the
`None` that returns false, and the n words it wrote are not used. The
words are spans into the text the call writes (EXPORTS.md).

## Compiler update 4

An imported LoJob passed by value works. Both Slice[LoJob] and
SlabView[LoJob] now require a local declaration (LSR1003). Use the
agreed word arrays when lending a collection of shared rows.

## Compiler update 5

The compiler and checker now use 91ed8193. The shared type declarations
stay flat. The updated compiler still requires a join for a record
containing another imported record. Use fresh full check evidence.
The Linux process step with e78b559e3 passed the 13 unmodified cases
in each form, all 49 replay batches, 17 mutants and 22 bypasses. This
step ran during the update. The Darwin assertion remains separate.

## Compiler update 6

The compiler and checker now use 335a4d45. A sibling can take
Slice[LoJob] from the host. A FixedArray of an imported record still
fails with LSR1003, so keep the word projections for shared rows.
Lean certify no_alloc fails across imports of the vendored TOML
modules. The combined graph therefore stages one base.lsrk made of
vendor/base fields, number and text plus the six vendor/toml modules.
Keep importing the original file names. The driver rewrites them.

## Compiler update 7

The compiler and checker now use 3214567e. `laser test` runs every file
it is given and reports each as an entry. A file with no `test_`
function, or a `test_` function with parameters, is now an entry error
that leaves `failed` at 0: require exit 0, `ok`, `entry_errors` 0 and
every entry `complete` (shared/check.sh, units/oracle/check.py,
oracle/check.py and oracle/joined.py do). A local `FixedArray` of a
record that nests records, or of one imported from another file, now
works and can be lent for editing, which lifts the Update 6 limit
above. The shared projections stay as they are: a published record's
layout does not change. A `u64` shift count of 64 or more is taken
modulo 64 on every arm (BLOCKERS.md).
