# Graph handoff

## For the lead

At aa4e82d684 both imports and targets still have ledgers only.
Reuse CliImport, CliSourceUnit, CliPackageDeclaration, CliPart and
CliGraphBase. No new cross-group record is requested. Please publish
the following operations on the corresponding owner leases.

* imports should accept the root and generation and return a per-use
  ordered slice of (import ID, target unit ID, step ID, refusal ID)
  after members expansion. Keep the original names and the rewritten
  scope available to the graph. Targets should supply the same
  generation's admission decision.
* packages should bind cli_declaration_read to the resolved file key,
  text ID and source ID and return the file, requirements and endorsed
  list IDs or the refusal with its declaration or use origin.
* syntax should lend mutable data slots by (file ID, declaration ID)
  and support attaching the loaded format, display path and shared
  text ID for the current generation. A failed read leaves the slot
  empty. The graph owns the distinct-key index.
* For the graph tail, supply the folded icon path, lexical owner,
  accepted origin and file result for each SVG in fold order. The
  driver and runner should accept both fixture payloads and report
  the observed diagnostic or event state.

## Oracle

The fixture runner uses the original test inputs and keeps stock and
adapted tests separate from capture. The script needs the parent CLI
oracle helpers as well as the environment in PORTING.md.

## Join order

Stage shared.lsrk, shared/{diagnostics,source_graph,source_table} and
the lead's vendor/base/{text,codec,digest} as siblings. Group order is
sources, static_data, load, data, walk, tail, media, bindings, tables,
ledger, redact, then the replay roots.
Use the shared declarations directly. The walk imports load and
the lead's table. Tail imports the same table and graph plus the
diagnostic batch. One joined replay tests walk and tail.

The lead's graph and table operations are adopted in the experiment.
The Rust adapter replaces thirteen calls across five modules.
It does not replace the live GraphBase. The live error origin and
relocation commits still need cli_source_resolve and cli_source_relocate
from the lead. The private traversal frames need no shared layout. A future join needs the producer leases
listed in [NEEDS](../NEEDS.md), especially syntax File, design folding,
checked types and lowering.

The graph run uses private scratch and independent stock and adapted
Cargo invocations. Compare test names as well as counts. Cargo reports
exit 101 for the stock depth case and the broader suite at this pin.
The isolated test still runs and its abort is recorded. Do not promote
a row based on the absence of additional failures. Check the individual
call substitutions in oracle/adapter/install.py before joining another
group's adapter.

Stage media before bindings, tables and ledger. The typed byte
range lives only in media. Bindings also imports data. Redact imports
the base text module. The fixture root depends on load, sources and
walk. Reproduction cases live in repro and are excluded from the
joined library. See oracle/adapter/controls.py for the entry list.
