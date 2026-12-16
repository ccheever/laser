## For the lead

The publication-files seam supplies the missing document operations.
region_tx imports the shared WebFile index and uses web_files_load,
web_files_find, web_files_content_rfind, web_files_insert,
web_files_splice and web_files_store. The map can return full bytes
through the imported row's body and body_len. No change to that
record is needed. Host settlement, Oxc template closure, import-map
markup and the publication census still require their own providers.
tx_lazy now gathers selected files and applies the pending batch in a
single K invocation. No path lookup, sort or file insertion is needed
from the host. The remaining input is the frozen plan encoding and its
keep-resource view. The publication map cannot supply either.
A future native and Wasm interface that can keep this index alive over
a host call would avoid reloading every file for each document read.

Use [order](order). Keep the frozen WebTxDoc and WebActivationCache
declarations. Resolve web_events_hook_error from events, web_regions_chunk,
web_regions_sri and web_regions_pairs from regions, web_keep_indices and
web_keep_digest from history, and web_mutation_request and web_mutation_gate
from mutation. The matching snapshots under vendor support standalone replay.
The plan code and num sources in order are unmodified upstream copies.
The three marker constants are WEB_TRANSACTION_BOOT, WEB_TRANSACTION_VALUE
and WEB_TRANSACTION_NAV.

The transaction cache now compares the entire digest and the actual keys
of the unreachable-destructive set. No interning table is required. The
frozen WebActivationInput still needs a companion for consumers of its
abbreviated digest. Keep the same build lifetime and key the following
row by input. The two handles address an ordered set and a 32-byte span.

```
pub record WebActivationKeyExtra:
	input: u32
	unreachable_destructive: u32
	constant_derives_digest: u32
```

For a full K handoff the projection owner needs to lend the facts behind
the output delta handle, including hooks, helpers, CSS uses, selectors,
list windows and handler names. The plan owner needs to lend either the
encoded frozen plan for kept resources or the header, tables, cells,
spans and pools that plan_encode expects. The split path needs a settled
route projection, template bindings and sibling paths. Static keeps need
the plan_element result and projected control, list and pane facts.

K owns the active bytecode walk. Supply immutable code, derive body pairs
and resource input pairs with exclusive ends. The route query takes the
same inputs and adds root and mutation continuation pairs. Keep action
order. Do not precompute an instruction list or intern source names.

## Historical join at 3185ddd2c0

The lead fixed the images import resolution before 03cc742837.

The 38 selected groups pull in history. All 580 source paths assemble
without a duplicate declaration. Native verification stops on the
images import. laser check gives 31 diagnostics including LSR0102 for
cl_text and LSR0203 for web_assets_url_for. The latter is already in
the joined unit from images/paths.lsrk. nodes/bytes.lsrk imports the
same symbol from images.lsrk. An unrelated vendored images.lsrk exports
cl_images_hint and cl_images_check_tag instead. Its SHA-256 digest is
e59bed971bae9f5618c93b77458f42accae63d63ccf54162b6f42175a8a021fc.

For the lead, resolve that peer import against images/paths.lsrk
before vendor basename lookup. In scratch, deleting only the import
line from webjoined.lsrk made laser check pass with zero diagnostics.
No sources, declarations or groups were dropped. This checks the
diagnosis only. The unmodified join failed before Wasm verification.

## Earlier join observation

At 6ec82e55c, the lead's held list excludes styles, windows and modules.
The peer resolver adds styles back for css/attributes.lsrk's escape.lsrk
import. Nine motion declarations then conflict with edits. The first
reported declaration is motion_easing_validate. A separate diagnostic
omitting CSS as well assembled 486 source paths in 38 groups and passed
laser check. The 39-group join remains blocked. No hold or shared file
was changed here.

## Verification after the publication changes

At integration revision 03cc742837 plus the transaction changes, the
lead's join.build selected 42 groups and the shared modules. The motion
crate is outside the 42 groups, as the lead subsequently clarified. All 30 transaction sources were in the 688-source
join. Native and Wasm each approved 43,935 sites and kept 19,138 checks
under 3214567e. The scratch join used the published group order. This is
a build result only. The integrated Cargo comparison uses the transaction
adapter, with the other groups' shipping Rust bodies.

## For the lead after aa4e82d684

The same scratch join with all 42 groups stops at ten conflicting
declarations in oracle/join.py before compilation. The exact same list
occurs without transaction. Nine come from bindings' core-eval route
vendor and routing/vendor/route/routing_route.lsrk. The two in codec
are rtQuoted and rtParse. The seven in location are rtComponent,
rtSegment, rtSearch, rtFragment, rtCanonical, rtIncoming and rtProtocol.
The tenth is web_split_stack in split/selector.lsrk and
history/route_split_cold.lsrk. The respective owners need to reconcile
these declarations. No hold or shared source changed in this lane.
The transaction input hash is unchanged after the merge.

## For the lead after 31a620780c

The transaction group now exports web_transaction_virtualized over
three borrowed columns. Rows are in node and binding order. The caller
passes the owning node type and binding kind as u8 and the property id
as u32. No shared record changes are needed. Standalone checks continue
to use the lead's shared WebFile implementation. Both targets built
without Rust source. Nine vendored base files match snapshot 007.

The 42-group scratch join at this revision and the 41-group control
without transaction have identical lists of ten conflicts at assembly.
The declarations are the same ten listed above. The group files and
shared order outside transaction are unchanged by this lane.

The recorder audit also identified a limit of the common interface.
For fields above u32::MAX, please add a segmented byte owner with u64
logical lengths and offsets, and a window operation returning a bounded
slice with the owner's generation. The shared file map would have to
retain segmented drafts through publication. Independent prefix calls
on the two halves of a data-k attribute returned 15 bytes where the
whole call returned three. A transaction reader needs state across
these windows. See research.md, sub-RFC D.

## Verification after 2eb275736a

The merge at 1412182eb5 leaves types.lsrk, shared/file_map.lsrk,
shared/adapter/file_map.rs, the transaction sources and base snapshot
unchanged. The 42-group join and the 41-group control again report
the identical ten declarations listed above. The newly published style
parts apply to other groups. The Plan value store supplies values and
their encoding. The keep digest needs the entire Plan encoding, including
the owner's PlanTable, PlanText and cell arenas. The borrowed Plan
boundary remains open.
