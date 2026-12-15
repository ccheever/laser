## For the lead

Keep WebDocument, WebDraft, WebRegionEdit and WebColdRegion as declared.
Use the lexical order of top-level K files. The regions directory is the
only writer for its 13 paths. Routing and pages are absent at initial sync.

The standalone build stages sanitize.lsrk, shared.lsrk and url.lsrk from
vendor/sanitize, with the unchanged base files. Resolve the sanitize import
against the assembled group when joining. bytes.lsrk imports shared WebSpan.
The group uses the lexical concatenation order. See coverage for the
current limits on the entry points.

The import of web_inline_digest and web_digest from chunk_policy.lsrk
uses the unchanged chunks policy implementation with base 006 in the
isolated build. Resolve the import in the combined unit. Both names
belong to chunks. No addition to types.lsrk is needed for these calls.

Regions needs three upstream interfaces before a complete split can run.
Please publish the following in the owning groups or supply equivalents.
All spans refer to a frozen byte store for the current plan generation.

* Routing should expose web_route_match(url: Slice[u8], store: Slice[u8],
  routes: Slice[u32]) -> i64 for draft samples, with a plan row index,
  -1 for unmatched and -2 for malformed input. Rows need name, pattern,
  render policy, parent, tab and notfound. Also expose ordered prelude,
  href helper and canonical pattern bytes for cold scripts.
* Pages should expose web_page_region_facts(page: u32, generation: u32,
  edit sites: Slice[u32], edit activation: Slice[u32]) -> i64 for scalar
  admission and activation edits. Sites need visible node, view, parent,
  arm, uniqueness, inactive and control flags. Activation needs opening,
  end, view start, view end and recorded control spans. Snapshot and
  active-walk owners must supply code reads, selected arms and timer gates.
* Chunks should supply the planned web_close_templates with ordered
  module references, closure and integrity spans, so split_drafts can
  finalize a cold file before transfer to publication.

Keep Rust active for all 13 rows. A passing isolated operation gives no
authorization to replace the shared build adapter.
