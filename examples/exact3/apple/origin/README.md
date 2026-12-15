# Apple origin in Laser K

Experimental. Keep the shipping crate. This is the interface plan. See
[coverage](coverage.csv) for the boundary actually exercised. K names
omit the ao_ prefix. Fixed-width words cross the boundary and Rust lends
the associated typed object for a single request. A refusal publishes no
new session. An unexpected trap discards unpublished work.

| Rust entry or type | K counterpart | Owner and lifetime |
|---|---|---|
| create_links exported as exact_origin_links_create_flat, exact_origin_links_create_projected or exact_origin_links_create_notebook | product | K selects reader, collection, writer, clock and wake. Rust holds the repr(C) registry at offset zero until take |
| exact_origin_links_projected, exact_origin_links_account, exact_origin_links_account_projected | product | Selection changes the reader independently of writer when choosing account |
| exact_origin_links_lists, exact_origin_links_list_seek, exact_origin_links_requests, exact_origin_links_requests_account | registry | K chooses the link action. Apple session owns callable entries |
| Product::new, for_plan, as_flat, into_raw, take | product, start | One owner transfers its selection once. Host boxes and frees it |
| OriginEngine(pub Collecting), Collection::Capability, opening, take_collection_work, deliver_collection, close_served, unsaved, unconfirmed, rollbacks_owed, unstored_replies, unshown_refusals | collection | Engine owns capability, work queue and counts. Each request borrows the engine |
| exact_apple_origin_start, collection::start, PROJECTED, projected | start | K orders decoding, selection and checks before lease. Writer owns directory, styled session receives launch and secure draws |
| Directory, open_next, open_next_when, open, close, destroy | directory | Store owns admission callback, epoch and OS handle. Close consumes the handle |
| Attempt, exact_origin_begin, exact_origin_pump, Pumped (Waiting, Ready, Refused) | attempt | K controls progress, wakes belong to host until last reference drops. Ready transfers exactly once |
| RetryAt (Never, Later, Busy), exact_origin_retry, exact_origin_message, exact_origin_deadline_ns, exact_origin_drop | retry, message, remaining, attempt | Attempt retains refusal text through drop. Waiting borrows a monotonic deadline |
| exact_origin_session_pump, exact_origin_post_released | session | Session owns the certified start. Pump prunes after settlement |
| exact_origin_view_open, open_wall, open_clocked, open_monotonic | open, bracket, boot, wall | K chooses samples and validates launch. System lends local time and elapsed readings |
| exact_origin_view_live_clock, deadline, wake | base, deadline, leeway, route | Session keeps a shared zero and absolute wake cutoff |
| exact_origin_view_press, text, scrolled, run, field_edit_queued | route, drain, held | Session queues arrivals, advances clock before each and retains first refusal |
| exact_origin_view_resize, take, acknowledge, refuse, error, free | session, verdict | Engine owns revisions until take. Session owns error bytes until next read, host frees transferred revision |
| exact_origin_view_take_haptics, identifiers, scroll_quiet, scroll_interactive, take_renewed | session | Host lends callback and cursor. Interactive and renewed do no work |
| exact_origin_view_native, native_decision, acknowledge_dialogs, set_presented_dialogs, image_sizes | native, image | Host lends slices. K checks tags and source bounds before dispatch |
| tests/support/thread_probe.rs exports exact_origin_probe_* | Rust fixture | Mutexes, notifications, measured stores and callbacks stay with the test host |

The view rows abbreviate the common exact_origin_view_ prefix.
Run `RUST_TREE=/path/to/exact3 ./check.sh` after sourcing the build
environment. Use `./check.sh bench` with the same environment for measurements.
