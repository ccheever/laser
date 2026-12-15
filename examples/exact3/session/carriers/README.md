# Session carriers

The interface covers session/src/carried.rs. The session lead owns the
public descriptors in ../types.lsrk. One channel owns each worker and
its mailbox. Each callback captures the generation that installed it.
The host executes I/O, locks, clocks, process and module callbacks. K
decides admission, delivery, release and wake publication under the lock.
Invoke wake callbacks only after unlocking. Never hold the lock across a
worker call or join.

| Rust item | K interface | State and transfer |
|---|---|---|
| Carrying, Starts, built (built_carrier) | ses_built_carrier, SesRequest | Host registers builder and fresh command callbacks. Channel holds the starter across restarts. |
| AppCarriers, From<Carrying>, From<Arc<F>>, with_module, with_collection_module | SesCarriers, ses_carriers_from, ses_carriers_with_module, ses_carriers_with_collection_module | Launch owns links until it consumes the one-shot factory. |
| AppStartup, ModuleFactory, COLLECTION_LINK, select_startup, start_module | ses_carrier_select, ses_carrier_start, ses_carrier_message | Launch supplies file results and engine handles. Selection and next effect belong to K. |
| CarrierStarts, Default, Clone, counting, count | ses_starts_default, ses_starts_counting, ses_starts_count | Debug observers share a counter of successful process starts. |
| Delivery, Carried, Hostless, new, ask, receive, failed | SesDelivery, SesCarrier, ses_carrier_new, ses_carrier_ask, ses_carrier_receive, ses_carrier_message | Channel holds a capability and source per live ticket. Failure releases pending tickets in key order. |
| CarrierChannel, new, with_starts, waking | SesCarrier, ses_carrier_new | All three constructors publish the same idle channel. |
| set_wake, session_owned, begin_pump, arm | ses_carrier_wake | Channel holds one callback and at most one posted signal. Replacing even with None transfers ownership. |
| ask, cancel, is_pending, receive, retire | ses_carrier_ask, ses_carrier_cancel, ses_carrier_pending, ses_carrier_receive, ses_carrier_retire | Inbox indexes live tickets and queued notices. The consumer takes a reply once or discards it on cancellation or reset. |
| start_app_with, module_carrier, arm_session, inline_ibex_carrier | ses_carrier_start, ses_carrier_wake, ses_carrier_ask | Session takes the installed module and wake link. The host supplies the compiler, worker and message sink. |

This table describes the target. See coverage.csv for current evidence.
Run ./check.sh with the pinned toolchain environment, RUST_TREE and private
CARGO_TARGET_DIR and LASER_CACHE_DIR. Use ./check.sh bench for the paired
wake transition baseline. Compare elapsed time for identical sequences and
report storage separately. No shipping decision follows from this sample.
