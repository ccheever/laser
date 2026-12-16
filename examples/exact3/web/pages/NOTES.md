# Pages integration

## For the lead

No new records requested. Use the default lexical join and one copy of
WebSpan from types.lsrk. Stage base snapshot 006 text, radix, number,
json, fields and pull unchanged. The extra exact-route, routespec and records
graphs are separate scratch libraries for the Rust experiment.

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
  owner, persisted, written and router bits. The private K frame arena and
  cycle marks live for one proof. Supply only the headers, reads, slots
  and location flag. The low result word is the stop code described in
  native_route.lsrk and the high word is its payload index.

The linked harness now uses web_records_refusal and routespec's
web_url_inputs_read. The added dependency libraries stay private to
the scratch build. The group has no new shared record requests.

* web_pages_enumerate and web_pages_winners take the packed rows and
  one result slice. web_pages_push takes the packed rows and the existing
  count only. K owns the permutation and merge scratch in all three calls.
* web_pages_segments reads @static and the borrowed pages_args value.
  A nonnegative return publishes that many packed spans (length above
  offset). -1 means too little scratch and -2 means no usable list.
* web_pages_prepend takes the canonical old array, packed URLs, the first
  index, cold and independent flags and the output buffer. K regenerates
  each consecutive filename and emits the entire prefix in reverse.
* web_pages_frontier owns a five-word queue cursor. A return of 1
  asks for a boot at state[1], 2 asks for admission at state[2], and
  0 ends the walk. Echo state[4] on completion. The engine provider
  must return active roots, effective children and Href values or a
  refusal. Never substitute an empty completion for missing data.
* web_pages_navigate requests lowering (1) and evaluation (2) in
  owner and URL order. The evaluator must supply the settled slot
  values, derive execution, route context, trap and send/command flags.
  web_pages_probe selects the stop. K chooses shell destinations and
  the last reason for each key.
* Shapes still needs to provide the content or deferred refusal for a
  site on a settled view. The census owner must retain that refusal.

See [BLOCKERS.md](BLOCKERS.md) for the three runnable request examples
and the retained Rust intervals. No sibling layouts were changed.

## For the lead — shared publication files and JSON

The pages join now imports WebFile and the shared load, find, insert and
store operations from shared/file_map.lsrk, together with base_json,
base_pull and base_unquote. web_pages_apply receives flat files, sorted
status keys, offsets and values, a word tape and three byte buffers.
Zero preserves both maps. A positive result is the returned file map
and consumes the status map. A short buffer returns -1, malformed JSON
returns -2 and a malformed transport returns -3. web_pages_routes reads
a route array before any visit. web_pages_entries returns successive
decoded ends and a deferred non-string sentinel. web_pages_admit now
also takes an exclusive u32 index, initially zero, retained between calls.

The shared map's flat and unflat carriers, WebFile offsets and K slice
lengths are u32. For a map larger than 4 GiB, please publish a segmented
load/store or request interface with u64 logical offsets and a way to
stream unchanged file bodies without copying them into one arena. The
shared Value reader also lacks the typed serde Vec visitor's wrong-root
error wording. The host currently formats only that shape error. The
engine boot and effective node walk are still needed separately.
