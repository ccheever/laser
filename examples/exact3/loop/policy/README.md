# Loop policy

The interface follows PLAN.md. This table maps the pin's surface to the
intended entries. See coverage.csv for what is implemented and exercised.

| Rust surface | K | State and publication |
|---|---|---|
| Owners, owner, shared | LoOwners | K builds both ordered lists over caller loans and publishes together after validation |
| Owner, path, owner, prose | LoOwner | Text IDs reference UTF-8 pool spans, prose is a flag |
| Shared, file, array, key | LoShared | Same pool, array_name projects array |
| Owners::parse | lo_policy_parse | K owns decoding, path checks, duplicate detection and first error |
| Owners::row | lo_policy_row | Read-only longest prefix scan returns a row index or all ones |
| Owners::coverage | lo_policy_coverage | Caller retains paths, K publishes ordered misses |
| Owners::shared_file | lo_policy_shared | K selects a shared spec or unit file |
| Owners::authorize, permission | lo_policy_authorize | K compares revisions and publishes ordered decisions. Submission and package data come from queue |
| Shared::matches, rows, changes | lo_policy_match, lo_policy_changes | K owns chunk boundaries, matching and changed paths through authorization |
| pieces::validate, ceilings, transition | pt_run operations 1, 2, 3 | Vendored K owns both parses and the returned prefix |
| check_transition, check_transition_with_changed | lo_policy_transition | K owns retirement, revision, file selection, links, counts and failure order. Inventory supplies source bytes |
| REPLAY, REPLAY_PATHS, REPLAY_SECTIONS | lo_policy_replay_name | Static UTF-8 literals, caller owns destination |
| replay_bounds | lo_policy_bounds | K decodes and publishes the three totals or first error |

Run `bash check.sh` with the lane environment and RUST_TREE set to the
pinned Exact3 source. The pure calls borrow storage synchronously. Discard
scratch and unpublished output on failure. Release a projection only after
the last lookup. No K call retains a host pointer.
