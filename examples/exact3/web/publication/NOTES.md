## For the lead

Keep the frozen descriptors. Publication uses private attempt state and the
existing WebBuild, WebDevSession, WebPrepared, WebCensus and WebProgress.
The group needs projection_page, projection_document and output_write to
execute builds. Please confirm their concrete argument lists, the table
owning page, path and asset handles and the release operations. The embed
writer takes validated HTML, shape, activation, CSS, deployment hash and
optional tag bytes plus history, router and haptic flags. Empty tag means
absent after validation. Preserve the private constants in the embed group.

The focused lead join passes for embed, sanitize, history, pages and
publication in GROUPS.tsv order. History currently supplies routing_bytes.
With routing added, web_routing_select shadows the import and
web_routing_hook is exported twice. At b6a8643bd, the all-group join
reports 34 conflicting declarations. Applying oracle/held.tsv leaves nine.
The dependency walker re-adds styles via css/attributes.lsrk importing
web_styles_html_css from escape.lsrk. Consider including only the escape
provider for that import while the printer is held. None of the conflicts
name publication.

### Minimal consumers for the missing providers

The three files in repro use the following proposed signatures. The
consumer needs an admitted page, the completed document file and the
outcome of an atomic publish. Each result is a handle into the provider's
table. We still need the diagnostic channel on failure, explicit handoff
and release, and the settlement handle from engine boot. The publication
attempt must not retain a loan into a provider after it returns.

```text
web_projection_page(plan: WebPlan, settled: u32, edit census: WebCensus) -> u32
web_projection_document(plan: WebPlan, page: u32, edit census: WebCensus) -> u32
web_output_write(destination: u32, draft: WebPrepared, measure: WebMeasure) -> u32
```

Run `python3 -B oracle/blockers.py` with the lane scratch TMPDIR to see
the unresolved calls. They are excluded from the production order.
