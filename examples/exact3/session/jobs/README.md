# Session workers and paint ingress

The session actor owns one handle registry. The ingress mutex owns a
single previous edit. These private owners lend no bytes across an
actor send. The shared types in [the plan](../PLAN.md) stay unchanged.

| Rust owner or operation | K entry points | Lifetime |
|---|---|---|
| Handles::start, verify | ses_handle_valid, ses_handle_key, ses_handle_start | One-based ticket assigned on insertion. The K table owns key and host bytes, the lexical index and admission order. |
| Handles::blocked, blocked_host, list | ses_handle_blocked, ses_handle_info | Use the first running handle in lexical order. No read consumes a handle. |
| Handles::finish | ses_handle_finish, ses_handle_elapsed | Retain verdict state and monotonic completion through session close. Wall-clock elapsed time saturates at zero. |
| Handles::wait, deadline | ses_handle_wait, ses_handle_deadline | Check the key before the one-day limit. Leave work live on a miss. |
| Handles::wake, Drop | ses_handle_wake, ses_handle_message | Consume each sender once. Compact parked rows in insertion order. A result at the bound wins. |
| Queue::offered, declaration | ses_paint_offer | Select direct web edits. Read or reuse the parsed design according to the host and predecessor lifetime. |
| Ingress::send, barrier | ses_paint_record, ses_paint_barrier | Compare the full host and target, including optional test ID presence or resolved declaration path and byte span. A barrier drops the predecessor. |
| Permit::change, publish, superseded | ses_paint_publish | Claim preparing once using a host atomic operation. Supersession cannot revoke a publishing permit. |

The Rust bridge supplies clocks, backing loans, threads, stage files,
channels, locks and the weak reference. It projects operations, work
metadata, verdicts and refusal codes. Host record decoding, style
literal validation, design path resolution and the Forma index remain
outside the K slice. The iOS test requires a dedicated simulator.
