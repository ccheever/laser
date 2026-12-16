# Links integration

## For the lead

At 9103dc16d5 the 115-file aggregate ledger accepts session
paths from clocks. The parent join now normalizes indentation.
The previous requests about these issues are resolved.

On the clean export of 7b8da27195 the parent ./check.sh joined
passed 114 preliminary checks, then oracle/combined.py:241 refused
a duplicate CORE_OK in vendor/engine/core/types.lsrk:2 and
styles/vendor/core/selected.lsrk:1. Please select these eight
definitions once after comparing their complete bodies. The parent
fragments contain byte-identical copies in the following locations.

- vendor/engine/core/types.lsrk supplies CORE_OK, CORE_OUT_OF_BOUNDS,
  CORE_INVALID_PLAN (also in styles/vendor/core/selected.lsrk),
  CORE_ALLOCATION_REFUSED, CORE_MALFORMED_RECORD and CoreSpan
  (also in styles/vendor/core/vm.lsrk), and CORE_INTEGER_OVERFLOW.
- admission/status.lsrk repeats CORE_OK, CORE_OUT_OF_BOUNDS,
  CORE_ALLOCATION_REFUSED and CORE_INTEGER_OVERFLOW.
- styles/vendor/core/vm.lsrk and admission/vendor/core/admission.lsrk
  both supply core_admission_compare.

All imported names resolve in the fragment list and every links
definition occurs once.

The links group imports CpKeptLinks and CpProduct from types.lsrk
and the three functions in shared/region_dispatch.lsrk. Keep the
shared module once in the parent via session shared_declarations.
links/dispatch.lsrk is in join.txt. cp_links_kept is now public so
the shared operation can use the existing standard slots through
an ordinary import. No record or operation needs to be redeclared.

Use cp_links_target for render, rows, occurrences and occurrence
with operation 0, 1, 2 and 3 respectively. The high word is the
operation-local provider index. Only index zero is installed here.
Keep the plan, typed program and provider loans alive for the call.
The host attempts the Any conversion. K selects the provider, absent
rows or Malformed at pc zero. The shared interface suffices for these
standard operations.

cp_links_edge accepts complete little-endian u16 chunks of the
active product's table at index zero. Reply 3 asks for another chunk.
The host never needs to concatenate a large table. cp_links_repeated
uses kind 0 for an ordinary field, 1 for a semantic tag and 2 for a
host style. The K dispatcher determines provider order, missing-value
handling and terminal errors. The group check replaces just those
two consumers in the scratch inspection.rs and field.rs. The lead's
session adapter already provides its own equivalent consumers.
Install each consumer once. Keep caller closures, typed borrows,
Turn, style and template operations at their provider boundaries.
Neither change transfers coverage of another group's file.

The frozen records are unchanged. links/join.txt keeps the standalone
fields and number files as the lead requested. We now use unchanged
base 007 files, including the Unicode flag and page tables. The parent
selects decimal, text, base_compare and integral providers once. The
local catalogue still maps the pinned portable property names and kinds.
Rust's store checks all 65,536 ordinals and replay covers every name.

The four links entry points named by PLAN.md remain cp_regions_with,
cp_carried_kind, cp_column and cp_publish. The optional cp_links_compare
ABI now takes an edit Slice[u64] for its cursor, with a two-word header
and an arity and child index per frame. Regenerate bindings. The
independent cp_links_scan cursor remains two u32 words. Its operations
and the admission request encoding are unchanged.

cp_links_source_table now supplies 640 source descriptors and all
4,480 successor indices in one loan. The index is the preset in the
upper bits and the set of applied operations in the lower seven.

The links group imports shared/plan_ref_types.lsrk and
shared/plan_ref.lsrk in plan_store.lsrk. CpLinksPlans supplies the
single allocation arena. Retain the allocation id in CpAdmitted.plan
through boot. Move it on success and release on refusal. Clone with
retain, resolve with payload and drop with release. Hold the same
exclusive loan across request, any exact-plan provider copy and answer.
The provider must pin each typed Plan at its nonzero payload id until
release reports that id. A weak-only split moves the payload.

Please wire all session and engine holders to this same table and
provider. app.rs:60,71,107 and style_snapshot/index.rs:36,56 and
style_snapshot/mod.rs:568,1310 in engine/core-engine use Arc directly.
publication.rs:34,108,164 already uses PlanRef and must share that
table. Direct Arc clones, weak observers and drops cannot be seen by
a K allocation id. Outside callers need a common handle API or a
bridge that observes all such operations. The no_std Rc holders need
the same protocol with source 1. The adapted std wrapper changes the
alias and cannot accept arbitrary Arc<Plan> unchanged. Keep links.rs
partial until the public boundary and those holders participate.

The group builds a separate owner with symbol prefix cpl_ and links
libplans.a once into the adapted package. The current parent join
does not supply the shared plan operations in its joined source.
Use that library once or include the shared declarations, operations
and owner once in the parent build. Do not create a table per session.
See oracle/holders.py for the native build and repro/plan_ref.rs for
the independently linked client. repro/direct_arc.rs compiled against
stock and failed against the overlay at line 8 with E0308, expected
PlanRef and found Arc<Plan>. repro/rc_owner.rs passed 65,536 histories
with native std Rc. It does not integrate the no_std provider.

The census remains a separate integration blocker. The two
dispatcher contracts need no new declarations. The outstanding
links.rs request is the public PlanRef boundary above.
