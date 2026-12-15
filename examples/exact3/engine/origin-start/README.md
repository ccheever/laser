# Origin start in Laser K

Experimental Unix port of exact-origin-start. The public interface below
is the intended split. See coverage.csv for the implemented subset.
The caller owns opaque Rust capabilities, paths, clock handles, closures,
worker and channel endpoints. K controls operations on those handles and
publishes results only on a completed transition. Each start has private
storage. A dropped report goes back to its sender for disposal. An
unexpected trap invalidates the operation and leaves its charge unknown.

| Rust public surface | K counterpart | State and lifetime |
| --- | --- | --- |
| account_directory, AccountDirectory::new, path | ost_path | K validates and builds directory bytes. The caller retains the immutable result. |
| StartRefused { name, path, why }, Why (all variants), Retry { Later, Never } | ost_message, ost_retry | Borrowed name, detail and stored identity. Only the caller retains the private log path. K owns presentation and retry policy. |
| Why::product_links, StartRefused::envelope, message, retry, Display | ost_decode, ost_message, ost_retry | K selects the named partition failure or unnamed decode error and emits UTF-8. |
| Collection, Capability, opening, take_collection_work, deliver_collection, close_served, unsaved, unconfirmed, rollbacks_owed, unstored_replies, unshown_refusals, paged_worker | ost_launch, ost_run | Engine owns capabilities and supplies completions. K orders requests, selects the worker and accounts for delivery. |
| Door::post, pumped, close, AsyncClose::detach_on_drop, worker_ended, begin_close (Worker and Writer) | ost_run, ost_writer | Host executes worker primitives. K orders wake marks, stops admission and chooses close mode. |
| Catalog, ProductLinks { collection, writer }, Launched { app_id, epoch } | ost_admit, ost_launch | Borrow the plan, transfer its checked selection to the opener and its writer links to the worker. |
| start, start_reading, start_admitted, start_account, check_installation_directory | ost_decode, ost_admit, ost_install | K orders validation, catalog and worker requests. Reader, product selector, catalog and opener are host callbacks. |
| Writer, into_worker, Drop | ost_writer | One worker slot, transferred once or released by close or detach. |
| Starting::pump, joining, deadline, Progress { Waiting, Ready, Refused } | ost_launch, ost_writer, ost_time | K owns launch and opening states and each wait window. Host provides monotonic time and the engine slot. |
| Started { engine, outstanding, refused }, with_door, door, answers | ost_run | Host lends the engine, substitutes the door or clones the channel handle. K owns counts across substitutions. |
| Started::pump, post_released, hand | ost_run, ost_hand | K drains reports, posts released batches, answers returned posts and charges spent capabilities. |
| Started::end, begin_close, Closing::pump, CloseProgress { Closing, Closed } | ost_run, ost_time | K snapshots obligations, requests cancellation, drains, then requests one close. Host owns callback and result channel. |
| Ended { unsaved, refused, unconfirmed, waited, unstored_replies, store_close }, Default | ost_run | K publishes final counts, wait and close outcome once. |

Run `RUST_TREE=/path/to/exact3 ./check.sh` in the pinned environment.
Use `./check.sh bench` for paired optimized account-directory samples.
