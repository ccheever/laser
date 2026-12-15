# Pages integration

## For the lead

No new records requested. Use the default lexical join and one copy of
WebSpan from types.lsrk. Stage base snapshot 006 text, radix, number,
json, fields and pull unchanged. The extra exact-route graph and records
bridge are separate scratch libraries for the Rust experiment.

* web_static_pages_read consumes a canonical URL and writes the relative
  file name. web_pages_row emits a complete JSON row, with tag 0 for
  exact URL, 1 for literal redirect, 2 for explicit entry and 3 for cold
  link. The document writer retains the output.
* web_head_emit accepts the resource owner's already quoted title.
  web_pages_query_free reads node triples (parent, arm, flags) and arm
  pairs (enclosing arm, dependency flags). Parent and arm handles start
  at one. Head and query binding are bits 0 and 1.
* web_native_route_prove checks one expression against packed dependency
  facts. A header holds optional resource, mutation and URL handles
  followed by start and end of the sorted slot read range. Expression 0
  is the root. Slot i has initializer i+1 and a mutation handle plus
  owner, persisted, written and router bits. Supply 2+3*slot_count
  scratch words. The low result word is the stop code described in
  native_route.lsrk and the high word is its payload index.

The linked harness uses web_records_refusal. It still needs routespec's
web_url_inputs_read for scoped reads and facts' engine boot, settled
roots, effective children, view/site and slot lookup, evaluation and
navigation probes. Those services currently run in Rust. No sibling
layouts were changed.
