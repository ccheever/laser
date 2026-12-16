## For the lead

The production join now reads owner.txt. The admission join check
uses the resulting vulkan.lsrk directly, including validation_view.
The oracle stages exact-gpu-manifest under dev-dependencies. The
reported viewport input has a permanent K test and Rust differential.
Linux x86_64 passed. Darwin arm64 still needs a local run.

The shared manifest vendor contains base/001/text.lsrk from before
snapshot 007. Please refresh it in the parent directory. Admission
links only the radix file, which compares equal to snapshot 007.

The first consumer uses shared/objects, pass_bindings, shader, surface
and offscreen without changing their definitions. Their lookup helpers
operate inside a K call. The persistent table loan carries bytes between
FFI calls. The keys reference the current frame and registry only.
Preflight borrows live objects. Publishing a generation, installing a
chain and resizing an offscreen target belong to their respective owners.

The preflight owner now consumes GvDescriptorView, GvAttachmentMip,
GvBindingView and GvMinimum with the published cursor. Please expose the
actual GvObjectEntry.payload registry and frame generation to the queue
callback. The current ValidationView lends Rust slices through group,
compute_group, bindings and layout. Each synchronous borrow gets a local
generation and its own error token. There is no frame error table here.
attachment_size returns the resolved size only. We need the view's base
mip and backing span to index the original chain. attachment supplies
sample count and format separately. GvAttachmentMip has neither field.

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

For limits.rs, the source already receives borrowed slices of layouts
and selected shader entries. It has no ValidationView lookup to move.
The adapter encodes each binding as group, binding, visibility, kind,
minimum and token. K validates the descriptor and advances the shared
cursor, selects the pairs or triples, schedules merges, computes the
limits and checks the caller's address width. The only device operations
are format_features and image_limits in response to K probe requests.
The original 2D GvFormatSnapshot remains unchanged.

For pipelines.rs, please provide a frame registry that exposes
GvShaderEntry.reflection and lends the selected entry's component
spans independently. GvEntryView has a single interface offset and
count. Rust StageInterface distinguishes inputs from outputs. Please
add the second span or specify the partition. Please also distinguish
a missing LocalSize from a present triple containing a zero. The
adapter keeps an output offset and a local-size presence marker.
K reads the directory, validates the component spans, compares names
and requests the layout and individual groups in original order.
The error from the requested borrow returns immediately. The current
ABI still combines reflection, vertex, interface, target and requested
declaration spans into one u32-sized word loan. Independent span
requests are needed to remove that aggregate bound.

In the 6af607bf61 aggregate, workers/owner/*.lsrk are enumerated as
workers/*.lsrk. access/join.txt already lists all six owner units,
but combined.py also opens the absent access/owner/order.txt. The
windows owner imports surface_entry.lsrk as an alias of surface.lsrk
in windows/oracle/run.py. The combined import resolver also needs
that mapping. The owner-paths check supplies these paths in scratch.
