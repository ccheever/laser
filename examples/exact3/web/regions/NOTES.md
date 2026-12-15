## For the lead

Keep WebDocument, WebDraft, WebRegionEdit and WebColdRegion as declared.
Use the lexical order of top-level K files. The regions directory is the
only writer for its 13 paths. Routing and pages are absent at initial sync.

The standalone build stages sanitize.lsrk, shared.lsrk and url.lsrk from
vendor/sanitize, with the unchanged base files. Resolve the sanitize import
against the assembled group when joining. bytes.lsrk imports shared WebSpan.
The group uses the lexical concatenation order. See coverage for the
current limits on the entry points.
