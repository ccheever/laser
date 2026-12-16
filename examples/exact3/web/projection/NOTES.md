# Projection integration

## For the lead

Keep WebSpan and WebPage unchanged. The page writer consumes the node
owner's admitted tags and attribute strings with a preorder index, and
web_projection_activate calls web_nodes_runtime with the producers'
helper bytes. Resolve webnodes.lsrk against the nodes group declarations.
In this group use lexical order and move imports to the top as usual.
For bindings the parent walk is web_projection_enclosing_arm(nodes, site)
over the same pairs used by facts. The style filter is the styles
owner's web_styles_node. The admission policy for CSS is
web_projection_css_action. No new shared type is required for these calls.

To retire the local preorder and activation loans, projection needs the
following producers for a common plan generation.

* Facts and core engine must expose settled roots, per-node site, parent,
  instance path, style, property, inactive and collection handles and
  initial head. Provide the active regions, placeholder flags, slot
  initializer and resource gate spans under that same generation.
* Census must expose ordered refusal and markup recording for each
  binding, handler and property plus ownership and dropped-key lookup.
* Nodes and CSS must supply validated mounted property and style spans,
  including image and ID references, dynamic exclusions and hoisted CSS.
* Transaction now exposes web_activation_cache_get for interned keys.
  The owner still needs to capture and replay the activation, page
  edits, emitted deltas and refusals for a returned handle. Viewport must supply its
  complete finish rewrite. Split must supply the navigation pane facts.
* Publication must drive the settled page and own final transfer. Its
  public adapter is needed for both the web and dependent suites.

Projection owns transient allocations, never the cache or generation.
On failure discard draft bytes. A caller must keep the view and edit
vectors private until the final activation commits.

## After integration 549c1a092f

Projection stages nodes in its declared order, including its kernel
schema and image imports. The projection text snapshot 007 is identical
to 006, which the nodes owner still checks. No extra base definition
is joined. Facts supplies navigation decisions. Its snapshot code
does not supply settled roots. Publication exposes preparation,
identity and diagnostic choices while Rust retains the compiler,
settlement and file maps. These APIs leave the generation boundary
above unresolved.

For bindings, the same generation must cover WebRowPlanDeps, the row
plan's code and arm handles, dependency set, fast slot and optional
key. A projection row address is valid only during the page call.
Do not use it as a long-lived handle for another plan generation.

## For the lead

At 549c1a092f the nodes group imports web_assets_url_for from
images.lsrk. The ordered images group already defines web_assets_url_for
in paths.lsrk. The joiner's vendor lookup instead picks
images/vendor/contract/lower/assets/images.lsrk, which defines cl_images_hint.
The four-group join of sanitize, images, nodes and projection reports
LSR0102 on cl_text and cl_put and LSR0203 on web_assets_url_for. The
38-group assembly also retains the import beside the local definition.

In oracle/join.py, when each imported name is already in origin and
the file names a joined peer, resolve the import against local declarations
before searching vendors. In particular remove the images.lsrk import
of web_assets_url_for when images is present and owns that symbol.
Keep the check that each name resolves. No type change is necessary.

I checked the diagnosis by removing only the redundant import from
the scratch join of four groups. The same laser check then succeeded
on 10 modules with zero diagnostics. The shared joiner is unchanged.

## For the lead

At 03cc742837 the joiner resolves a name already defined by a joined
group. This addresses the earlier images.lsrk request. Keep the shared
plan view and code layout. Projection uses shared/plan_view.lsrk,
shared/adapter/plan_view.rs and the active group's resource input and
instruction walkers. The local webactive.lsrk module name stages those
two symbols for standalone builds. Include active and shared in the
projection join alongside nodes and its imports.

The plan rows and the slot, resource and argument spans requested above
are available. The missing input is the booted engine generation. Please
provide the owner of project_static_snapshot_at and a loan tied to that
same generation for view_sites_all, active_regions, head, properties,
journal, event targets and frames. Paths need ordered steps with region
ID and optional wide arm ordinal, preserving row steps. Do not replace
an absent arm with ordinal zero. The plan-analysis owner also needs to
accept ordered Code spans and HandlersId rows for Reads::of_codes.
Projection now supplies both without Rust traversing the plan.

Transaction supplies structural keys, activation and shape payloads and
flag union. A handle still needs its opaque payloads and page edits
replayed against that generation. The shared file map does not boot
the plan or publish its settled products.

### Integration at aa4e82d684

The complete assembly raises ten conflicts both with and without
projection. Nine are route declarations in bindings' core-eval vendor
and the routing and regions snapshots. The other is web_split_stack
in split/selector.lsrk and history/route_split_cold.lsrk. Please align
the route vendor sources and qualify the two private stack helpers.
The smaller join of embed, chunks, sanitize, facts, images, active,
nodes and projection automatically picks up shared. Its 16,833 lines
contain exactly one definition each of web_projection_painted,
web_active_walk, web_view_valid and web_assets_url_for.

The eight-group subset omitted private dependencies in active. Add
events, hooks and controls. With those 11 groups and the automatic shared
peer, the lead assembler produced 23,086 lines. The unmodified result
passed laser check on 8 modules with zero diagnostics under 3214567e.
The previous complete-assembly conflict at aa4e82d684 is independent
of this check.
