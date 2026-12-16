## For the lead

Use [order](order) for the surfaces group. It includes the private
SHA-256 helpers used by the windowed writer. Those definitions come from
the records group's linked base helpers. The lead join can deduplicate
them. Supply chunks' policy and sanitize's escape functions as before.

The shared WebSpan and WebFile lengths are u32. For heads and drafts
larger than a slice we need one agreed paged byte store across chunks,
sanitize, publication and surfaces. Please add a descriptor keyed by a
store handle, u64 start and u64 count, plus operations to lend a bounded
range and publish the finished page list. Preserve the frozen rows. The
consumers here are web_emit_streaming_document_head (import map, inline
CSS, origins and the four results) and web_surfaces_attach (paths, active
documents, region scripts and unpublished replacements). The current
web_files_load and web_files_store flatten to a single slice with u32
lengths. The two negative probes in repro illustrate the remaining limits.

The adapter can already leave an opaque body with the caller. For sorted
document paths, web_surfaces_payload returns 0 for a retained body, 1 for
a body to supply, 2 for an overwritten asset. Supply an empty body for 0
and 2. Restore only mode 0 from the original map after K succeeds. A
document named sdui-csp.json must be processed before the manifest replaces
it. Discard the whole draft on a negative status.

web_plan_uses_sdui takes header pairs followed by semantic literals. It
can be called in bounded batches until the first match. web_push_surface_attr
takes one literal, empty when absent. For these predicates and frame origins
the caller may use the first web_surfaces_probe_bytes bytes rounded down
to a UTF-8 boundary. Even the shortest truncated prefix is too long to
match. Do not shorten an import, URL, digest or style this way.

K now supplies the bytes and both parameters for each compression request.
The only external operation there is the C Brotli encoder through brotlic.

## P2 providers

The integrated P2 auth case reads the active group's K account script.
Publication's web_build returns a job. The rest of P2 needs a settled
site and embed file tree from a source fixture, including the route,
transaction and asset findings. See repro/p2.lsrk for the provisional
operation. The demo-client.mjs and tx_wake.rs checks read source directly.
