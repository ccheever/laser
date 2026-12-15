# Apple delivery

Experimental interface. Names in the C column omit exact_delivery_. The coverage table records which parts work. The caller must keep the handle live, borrow a reply only until replacement and release each retained marker separately.

| Rust | K counterpart and owner |
|---|---|
| BootstrapTrust, CrashMarkerSlot, HostConfig, HostSession, SignedUpdateBundle, SignedUpdateMetadata | exact-delivery reexports. The dependency retains the opaque session, trust, leases and marker. |
| AppleDeliveryHost, session, session_mut | ad_step selects the session slot and the reply and error slots. The host lends backing storage. |
| open_json, open_json_with_prior, open_bootstrap_json, open, open_with_prior, open_bootstrap | ad_open validates the arguments and selects launch mode. del_prior classifies the boot id. |
| status, open_asset, report_unhealthy, stage_metadata | ad_step requests the operation and ad_finish publishes or clears outputs. |
| mark_first_pixel, mark_healthy, mark_abnormal_exit, mark_clean_exit, suspend, resume, abandon, has_boot_attempt | ad_step requests session changes and queries. |
| crash_marker_retain, crash_marker_mark, crash_marker_release | ad_handle gates separate host references. |
| stage_blob_file, activate, activate_with_clock, apply_update, apply_update_with_clock | ad_step validates in order and requests open and staging. ad_clock accepts clock completions. |
| error, close | ad_handle selects borrow or destruction. |
