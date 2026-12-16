# Integration notes

Use the manifest in [sources.txt](sources.txt) as the last group in
[PLAN.md](../PLAN.md). The group reuses the lead's frozen types, foundation,
design package policy, checked jobs, CLI preparation, Plan admission and
bindings. Tests and adapter modules are private to the group.

## For the lead

Use the new ClEntryMemo session per lowerer. Domains 0 and 1 retain
prop and style code ranges. Domain 2 stores type IDs. Separate sessions
of the same type hold derive IDs and membership of the combined canvas
target set. The Rust per-component canvas scan is still upstream.
On a miss the builder produces the range, then the owner stores it.
ClEntryCapture has separate sessions for opaque path bytes and UTF-8
candidates with a strict flag. A short read publishes the required
size and leaves the cursor unchanged. All new private row types are
local. The new batch selector consumes the existing ClDiagnostic
projection and returns a group and original index per retained error.

Please publish a generation-bound resolver from ClDesignScan.rows
to the captured ClRow and ClLeft stores alongside the retained Forma
payload. The existing public scan fields and commit operation preserve
the handles. The integrated design pass still creates their contents
in Rust. The entry job also needs the checked expansion producer
and the existing ClElementStep populated from the active occurrence.
The examples under [repro](repro/) hold the exact inputs or ownership
boundary. For the two persistent owners the group driver stages
private helpers with the selected owner and emits separate native
libraries. The plan-wide library uses the normal sources.txt order.

No change to the frozen records. Keep row zero available as the empty
range for context vectors and a default Left. Use CL_NONE for None.
ClLowerOptions.stop and ClLowerCx.stop hold the optional ClStopMode
tag directly (0 through 2, absent CL_NONE). The CLI builder instead
takes zero for normal operation and 1 through 3 for the stops.
ClEntryParent holds just the fields changed by an element descent.
After successful preparation, call cl_entry_enter, visit the children
with a fresh order counter, then cl_entry_leave even on refusal. A
failed enter leaves both parent and stack unchanged.

The entry group needs the following providers to connect the complete
K path, as tracked in [NEEDS.md](../NEEDS.md).

* Elements must deliver the prepared ClElementStep and the child walk for
  the active checked file and builder, including region scopes, conditional
  arms, slot order and SVG substitutions. There is no elements manifest at
  the tested integration revision.
* The syntax and types owners must supply selective and inline expansions
  and live scoped inference. A closed file may need a fresh checked
  expansion. Do not retain the old expression or builder indices across it.
* The design and Forma owners must supply the materialized folding walk,
  including the parameter and package reference facts, plus typed scan
  and row payloads. Assets must provide the retained icon observations.
* The declaration and expression owners must populate the actual Plan
  tables and submitted bodies. Collections needs a live account callback
  and CollectionPlan validation and encoding. The ordinary Plan builder
  alone does not produce that envelope.

The request constructors select a policy. The adapter uses the synchronous
preparation and revisit operations. For the joined path call
cl_lower_for_port_tier after hole and port checks. Use cl_cli_plan_reply
for the actual preparation passes. At phase 13 begin cl_lower_with_sites
on the sealed file. Require app.phase 1 before cl_entry_open, lend the
active checked job to each region, and drive cl_lower_body with real
declaration and view replies. Use cl_cli_build_admit, cl_cli_build_encode
and cl_cli_build_publish for phases 37, 39 and 41. No phase 13 success
reply is supplied by this group. A claimed success without a sealed
output is a misuse. Discard a failed generation, including its indices,
builder tables and output suffix.

Drain capture once on return from the body, even on an empty refusal.
The recipient retains the generation containing those six rows. Keep
the warning view separate from the selected expansion. Merge asset,
body and unnamed refusals before display rewriting. cl_entry_finish
requires an authentic output range for successful publication and an
idle checked job. On cancellation drop private stores after closing
their operations. A trap invalidates all unpublished state.

The disposable adapter uses a compiler wrapper for its generated Rust
bindings. It uses a separate Cargo target
to isolate adapters with overlapping dependencies.

In the previous six-file entry build at 31a620780c the 642-file source from groups.assemble followed by
import_records fails at collections/session.lsrk and metrics.lsrk.
The first missing constructor is plan_builder_empty. The full diagnostic
is in [the join log](oracle/combined-failure.log). In groups.build_join,
after the identity check and before import_records, apply the existing
collections/oracle/linked.py parent(source, work) helper. It selects the
Plan builder and table declarations and stages the style API as a
sibling. The same consumers are present without the entry group.

That helper alone results in [two collisions](oracle/collections-failure.log)
between the private scale helpers in params and the collections API.
Before applying parent(source, work), qualify both the definitions and
the local calls in just the two params fragments. For
params/vendor/kernel_flat.lsrk and params/kernel.lsrk, replace
`ks_scale_column(` with `cl_params_ks_scale_column(` and
`ks_scale_evaluate(` with `cl_params_ks_scale_evaluate(` at word
boundaries. There are six affected sites. Leave collections/metrics.lsrk
and the rest of the join untouched. The test uses a three-module scratch
build with the original types.lsrk and the generated api.lsrk sibling.

Reproduce the candidate fix from entry with
`python3 -B oracle/join_probe.py` in the same environment as check.sh.
The files are assembled under CARGO_TARGET_DIR. On 31a620780c the
three modules matched the scratch check byte for byte and that check
reported zero diagnostics. The script runs the additional Lean check.
The changes are for the lead's assembly step only.

The [updated 645-file scratch assembly](oracle/join_probe.json) certified
36,748 of 58,450 sites on 3214567e. The extra three sites in each
params fragment listed in that report count qualified names.
