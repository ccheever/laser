# Graph handoff

## For the lead

The public records in shared.lsrk cover the exposed graph. No edit to
that file requested. This group stages the lead's siblings in scratch.
Imports and targets each have only coverage.csv at the initial checkout.
The missing providers are entry and member reads, scoped import rewrites,
use diagnostics, package declaration traversal and target admission.

## Oracle

The fixture runner uses the original test inputs and keeps stock and
adapted tests separate from capture. The script needs the parent CLI
oracle helpers as well as the environment in PORTING.md.

## Join order

Stage shared.lsrk, shared/{diagnostics,source_graph,source_table} and
the lead's vendor/base/{text,codec,digest} as siblings. Group order is
sources, static_data, load, data, walk, tail, then the replay roots.
Use the shared declarations directly. The walk imports load and
the lead's table. Tail imports the same table and graph plus the
diagnostic batch. One joined replay tests walk and tail.

The lead's graph and table operations are adopted in the experiment.
The Rust adapter replaces nine individual calls across four modules.
It does not replace the live GraphBase. The new private traversal
frames need no shared layout. A future join needs the producer leases
listed in [NEEDS](../NEEDS.md), especially syntax File, design folding,
checked types and lowering.

The graph run uses private scratch and independent stock and adapted
Cargo invocations. Compare test names as well as counts. Cargo reports
exit 101 for the stock depth case and the broader suite at this pin.
The isolated test still runs and its abort is recorded. Do not promote
a row based on the absence of additional failures. Check the individual
call substitutions in oracle/adapter/install.py before joining another
group's adapter.
