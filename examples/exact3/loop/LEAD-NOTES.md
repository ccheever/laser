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

## Inventory

Please expose the read_json error path and message as LoSpan values
and the line and column as u32 positions to process. Preserve the
difference between an absent holder and corrupt data. Use the existing
record layouts. Please document the projection or typed decoder in
NOTES.md when it lands. Process still uses its own Holder decoder.

## Dispatch

Two original scheduler tests exercise hourly.rs without reaching admission.
Please expose the worker_count failure and the absent browser_limit
record default for rerunning the lead overlay once the dispatch group lands.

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

### Seam: unit catalog (published)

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
