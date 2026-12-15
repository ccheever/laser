# Static web pages

This group follows [the web plan](../PLAN.md). The table is the interface
target. [Coverage](coverage.csv) records what actually runs. All public
production items here have crate visibility. Rust integration tests and
their helpers stay in Rust.

| Rust item | K counterpart | State owner |
|---|---|---|
| static_pages::valid_root | web_pages_valid_root | Borrowed fragment id, no retained state |
| literal_escape_redirect_row | web_pages_redirect | Pages writes escaped pattern and redirect fields into draft |
| parse_exact_paths | web_pages_host | Manifest owner lends capability, pages selects mode or refusal |
| is_scalar_session, live_route_arms | web_pages_scalar, web_pages_arms | Pages decides eligibility, regions supplies selected guards |
| project_node_markup, live_node_markup | web_pages_markup | Pages selects operation, markup supplies content and census retains deferred refusal |
| is_static_pages_route, has_static_pages | web_pages_static, web_pages_any | Pages reads plan rows without decoding page arguments |
| expand_route_documents, push_static_documents | web_static_pages_read, web_pages_push | Pages builds ordered URL and file pairs, rejects duplicates before appending each row |
| enumerated_urls | web_pages_enumerate | Pages sorts and deduplicates URL indexes, publication takes receipt |
| check_url_continuity, refuse_external_pages | web_pages_continuity, web_pages_external | Pages owns dropped URL count, first cause and remedy |
| head::field, enabled | web_pages_field, web_pages_enabled | Plan lends node and property tags |
| helper, patch_end, simple_patch | web_head_emit, web_pages_patch_end, web_pages_patch | Pages owns script and single hook replacement, projection takes bytes |
| DEFAULT_LIMIT, MAX_LIMIT, parse_closure_limit | WEB_PAGES_DEFAULT, WEB_PAGES_MAX, web_pages_limit | Pages checks manifest integer before narrowing |
| KnownUrls, new, with_limit | web_pages_known | Pages owns seen set, ceiling and concrete count per build |
| populate_cold_urls, entry_documents, cold_documents | web_pages_populate, web_pages_entry, web_pages_cold | Pages owns worklist and ordered row insertions, engine supplies settled nodes |
| apply_statuses | web_pages_statuses | Pages assigns statuses to document rows, output owns files |
| native_route::Proof (Static, NotCandidate, Refused), is_static | WebRouteRecord.proof, web_pages_is_static | Proof tag plus reason handle retained with document |
| NodeLocation (node, file, line, column), SlotReason (Owner, Persist), LinkEffect (Request, Command) | web_pages_location and declaration-order tags | Source map lends location, pages holds offsets into names |
| Reason (Resource, Mutation, Slot, Timer, PendingRequest, StateBinding, UrlInputBinding, Handler, LinkEffect, LinkSlotWrite, LinkFailed, BootFailed, UnmappedNode, MissingOwner, Unproved) | WebRouteRecord.reason and web_native_route_prove | Pages chooses first refusal and payload, publication retains result |
| SplitOutcome (shells, stripped, scripted, verified_template_modules) | web_pages_split | Regions supplies immutable file and shell facts |
| RouteRecord, new | WebRouteRecord and web_pages_record | Pages owns skip and script flags until settlement |
| prove, settle_reasons | web_native_route_prove, web_pages_settle | Pages owns slot closure, traversal, probe and reason map, engine lends snapshot |

A synchronous writer borrows validated UTF-8, u32 indexes and output
capacity for one call. Return the i64 prefix length on success, -1 for
capacity, -2 for invalid text and -3 for invalid tags. Discard scratch on
failure or trap. No reference crosses a build generation.

Run `./check.sh` with RUST_TREE, EXACT3_PIN, LASER, K_PIN, LASER_LEAN_CHECK,
LASER_CACHE_DIR and CARGO_TARGET_DIR set. The planned `./check.sh bench`
workload is fragment mount validation. Compare alternating optimized Rust
and K elapsed times for identical root strings and checksums. Record raw
pairs and memory. This is a leaf baseline with no shipping decision.
