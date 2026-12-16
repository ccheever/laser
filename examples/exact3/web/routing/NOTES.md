## For the lead

The routing group imports route_run for URL spelling from
routing_route.lsrk. This is a single side module containing the
route owner's unchanged join inputs and an import of base_validate.
The row and record writers call base_quote and produce compact key
order directly. History's scope_key still expects a mutable Value for
appending eligible slots and hashing. The regional codec interface
still consumes Value rows and a Rust CodecSpec. To remove those return
conversions we need a scope_key accepting the encoded prefix and a codec
accepting the selected route indices plus the plan projection. Static
page rows and escape redirects are still supplied as Value by pages.
K now looks up duplicate output names among the prior document paths,
including files expanded by static pages. The adapter still lends the
list of prior paths. Keeping that list across calls needs publication
state from the same owner that appends static pages.

The shared view supplies the string pool, two-word string spans and
web_view_str_is. It has no routes. The required per-route supplement is
name string id, pattern string id, notfound bit and raw RenderPolicy,
in declaration order. The two accepted policy tags are Request and
Client. The initial read also admits Build. This supplement and the
enum tags can move into shared/adapter/plan_view.rs when other groups
need them. No local replacement View is declared here.

The route owner answers the two param_names queries via route_run.
The five str::matches calls in route_requests.rs count JavaScript
template markers, which the routing K writers already check. None
performs a URL lookup. There is no retained publication handle to pass
to route_again. To remove the rest of the adapter we need settled
LaunchSet terms, refused rows, route guard ranges, source and fetch
parameters with type ids, page indices, placeholder presence, carried
request output and expression helper state. The published plan query
tables do not represent these inputs or their updates.

The public entry points are web_routes_emit and web_route_requests_emit.
Both consume UTF-8 slices synchronously and
write caller-owned unpublished output. History must provide the scroll
draft before web_routing_session and finish retention before web_routes_emit.
Expressions must provide helper definitions and a script wrapper. See
oracle/adapter/session.rs and oracle/adapter/launch.rs for the current call
order and flags. The first six transport bits are WebTransport fields in
declaration order. The next three are launch, normalized and keep_headers.

The three words in web_routing_document meta are lengths in bytes of HTML
and preconnect, then the number of sorted source indices following them.
They are private to the bridge. Intern accepted results before constructing
WebLaunch with handles. A negative result discards the entire draft.
The joined provider probe also exercises the location, codec, retention,
request and activation writers listed below. The remaining inputs come
from the page, expression, carried-source and census owners.

Join top-level files lexically. Import WebSpan and WebTransport from
types.lsrk unchanged and text, json and number from snapshot 006 with
their transitive imports. The six base files match snapshot 007 as
well. Place shared/plan_view.lsrk and vendor/route/routing_route.lsrk
beside the joined source. Use the shared adapter at
shared/adapter/plan_view.rs for the request projection. No local order
file is needed. Include chunks.lsrk in the lexical join. The link cursor
borrows eight u64 words across calls. The cut cursor uses three u32
words. The opaque launch fields use numbered references in the
unpublished HTML and are resolved before a Launch is returned. To
address larger aggregate plan tables we still need shared string spans
that can name the window as well as its local offset.

The full run now joins history/route_moves.lsrk once, before routing.
Routing borrows the six-word instruction projection and calls web_stores_live
twice only for a block that can store the router. The lead already includes
history. No extra copy is needed in the integrated source.

## Provider refresh

The mutation group now has web_mutation_request for plain requests and
web_mutation_assemble, which calls web_mutation_emit for the frame and
returns activation ranges. The checks under repro use the actual signatures.
The carried request still needs the source owner. Route activation still
takes its earlier page edits and expression output from Rust. The joined
provider run also consumes the routespec group's codec and location
projections and history's retention writer. See providers.json for actual
reach. No routing-side import of a provisional interface remains.

The name table grows with distinct parameters. An optional second work
counter records bucket visits independently from byte comparisons. The
launch writer borrows the incoming packet, owns its admitted records and
sorted sources in local arenas, and copies source ordinals out only after
success. The Rust boundary still constructs the input packet and publishes
the returned bytes and indices as a Launch. The group join needs no new
shared types.
