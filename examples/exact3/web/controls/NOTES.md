## For the lead

Keep the lexical group order. The imports from types, text and json are
all at the front of a_boundary.lsrk. The fixture-only core-engine and
libm vendor files do not belong in the production join.

No change to the frozen record definitions is needed to build this
group. For the next integrated pass, expose the following borrowed views
from the owners. These signatures describe the local transport in
oracle/plan.rs, oracle/inputs.rs and oracle/adapter/flags.rs.

* From events and active, provide event kind, action, arguments, and
  ordered slot and derive reads per lowered handler including route input
  membership. Use one based absolute links in the input to
  `web_control_admit(x: Slice[u32], edit m: Slice[u32], edit result: Slice[u32]) -> i64`.
  The ancestor, binding and write rows are documented in README.md.
* From projection, expressions and regions, provide the included and
  repeated flags, lowered editable status, bound and reader flags,
  pressed button tag, choice literals, route selection and generation.
  Freeze these before calling controls. For cold subjects the controls adapter now uses the K
  core-eval library. Supply the six table counts and record widths,
  raw bytecode and strings, parent tables and derive descriptors.
  The guard consumes the Boolean or option tag of a completed value.
* Keep the early verdict once per plan generation. Give wrapper consumers
  the document handle before projection. The source row in the result
  addresses the parallel origin table, including declaration and binding
  lookups. Carry strings and map handles with that generation.
* The hooks owner packs the 42 flags in flags.lsrk declaration order.
  Retain the existing shared activation path when bit 1 of
  web_control_flags is clear. On the text-only path use the K writer
  and row parts. Each result is a length with no NUL terminator.

Link one copy of the core-eval service separately from the combined
web module. The group check stages the service using its modules file,
with base exports removed by the evaluator join. Keep that dependency
out of the top-level web source enumeration.

### Combined assembly

At 549c1a092f controls, events and embed pass on both targets. Each
target has 2,746 Lean approvals and 1,125 retained checks. Wasm passed
5,616 controls and 189 embed comparisons, four event lowerings and
eight listener checks. Snapshot 007 is identical to 006 for the seven
base files we use. All thirteen evaluator base files match 007 too.

The 42-group build and the 38 groups left by oracle/held.tsv both fail
with LSR0203. nodes/bytes.lsrk line 2 imports web_assets_url_for from
images.lsrk. The join already contains that public function from
images/paths.lsrk line 31. The import instead picks up
images/vendor/contract/lower/assets/images.lsrk. That file defines
cl_images_hint and needs private helpers such as cl_text and cl_same.
All 30 certification errors name this file. Removing controls from
the 42-group build keeps that import error and all 30 of those
diagnostics. It also leaves unresolved references to controls.

Please resolve the nodes import to the existing definition in the
joined module before looking up images.lsrk by vendor filename. The
specific import should disappear from the combined header. No change
to the shared types is needed.

I tested this on the assembled 42-group source in scratch. I removed
only `from "images.lsrk" import web_assets_url_for` from the header.
Running `$LASER verify webjoined.lsrk --target=native64 --lean --json`
then exited 0 with ok and lean_certify_ok true and zero entry
diagnostics or certification errors. Lean approved 41,012 of 58,982
sites. This tests the proposed resolution on native64 only. The
shared assembler and the results of both official attempts stand.

### After the audit

The lead joined the import fix at 7c0eb90c38. At 03cc742837, no
further edit is needed for the images dependency. Keep the separate
core-eval service in the link. Its new module list includes the tests
in review_test.lsrk. The default controls positions in GROUPS.tsv
and the frozen types still work.

For text readers the Rust bridge now passes separate tag and index
arguments to reader_choose, reader_value and text_parts. The compact
ABI remains for callers with a 56-bit payload. For unconditional
mounts, ancestor requests one parent at a time, so the bridge needs
no duplicate node table.

### After aa4e82d684

The new events source imports walk and plan_view. Those bring active
and shared into our focused build. Active also needs hooks/cold.lsrk
through direct calls, so the harness includes hooks. Our order file
lists the six production base modules before the lexical controls
files. This prevents active/vendor/markdown/json.lsrk from masking
the module that supplies base_quote. The compact web_controls_reader
signature used at hooks/rows.lsrk line 57 is preserved. The focused
integration passes both targets and the wasm comparisons.

Please coordinate the ten full-join conflicts. Both the 42-group
attempt and the same assembly without controls report exactly these.

* bindings/vendor/engine/core-eval/vendor/route/{codec,location}.lsrk
  and routing/vendor/route/routing_route.lsrk disagree on rtQuoted,
  rtParse, rtComponent, rtSegment, rtSearch, rtFragment, rtCanonical,
  rtIncoming and rtProtocol. Use the same route revision for those
  declarations or give the distinct private helpers unique names.
* split/selector.lsrk and history/route_split_cold.lsrk both declare
  web_split_stack differently. Share the implementation or give the
  history helper a history-specific name.

The original images conflict is resolved. None of these declarations
is in controls. No change to the shared types is requested.
