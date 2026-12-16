## For the lead

Please reconcile the root inventory with the standalone owner rule
in PLAN.md. combined.py rejects workers/compiler.lsrk, compiler_owner.lsrk,
handoff.lsrk and warm_queue.lsrk, then would reject the five files in
admission/owner.txt. The workers notes require a separate native owner.
The scratch `joined manifests` run stages the listed sources and adds
the admission owner with its imports from interfaces.lsrk and shared.lsrk.
The ordinary shared invocation remains a failing check.

The shared manifest vendor contains base/001/text.lsrk from before
snapshot 007. Please refresh it in the parent directory. Admission
links only the radix file, which compares equal to snapshot 007.

The first consumer uses shared/objects, pass_bindings, shader, surface
and offscreen without changing their definitions. Their lookup helpers
operate inside a K call. The persistent table loan carries bytes between
FFI calls. The keys reference the current frame and registry only.
Preflight borrows live objects. Publishing a generation, installing a
chain and resizing an offscreen target belong to their respective owners.

GvObjectEntry.payload and GvShaderEntry.reflection are indices, but no
published row maps those indices to typed validation view group entries,
attachment mip sizes or shader reflection lists. Please publish the
payload span layout, registry generation and consumer lifetime from
the queue and objects owners. For each group binding we need binding
number, resource kind, handle index and generation, offset and byte size.
For each shader entry we need name and interface spans, local size,
binding and vertex-input spans and the layout digest list. Neither the
actual device nor the queue's live Rust references can be retained
across a K invocation.

The object fields in src/resources.rs lines 512, 526 and 561 take
BTreeMap<(u32,u32),u64>. Please use the shared minimums span for those
payloads when integrating the object owner.

The limits owner now consumes shared/format_properties, context and
adapter. It takes the granted physical device and its maximum buffer
size. Ranking candidates, polling for device loss and retaining an idle
lease belong to queue creation and teardown. No such operation occurs
in preflight/limits.rs. The scratch object overlay carries K's sorted
minimums prefix in all four resource declarations, including the
constructor argument at resources.rs line 1124.

GvFormatSnapshot lacks max_extent.depth. The 2D admission checks never
read it. Add a max_depth field before a consumer requires 3D images.
For very large reflected sets, please publish chunkable binding spans
and a continuation cursor for ordered minimums across object loans.

The pipeline owner consumes GvMinimum from shared.lsrk and the shader,
object, pass and format lookups from the admission owner. Rendering
and compute still need a canonical checked descriptor view. Please
add a span of GvMinimum rows per selected pipeline and indexable group
binding spans with their resource fields. Dispatch now borrows up to 4,096
bindings per request for one minimum at a time. The bridge still has to
obtain those lists from ValidationView. For a shader entry, publish
the checked name slice and reflection offsets with the generation.
Please specify how a consumer returns the shared view's own error
at the exact point where the descriptor, binding or entry is read.
The adapter currently collects the view before entering K.
