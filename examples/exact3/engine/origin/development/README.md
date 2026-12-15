# Development entries for the origin engine

Experimental port of `exact-engine-origin-development`. The development
crate owns two synchronous operations. It has no state between calls.

| Public Rust item | K counterpart | Ownership |
| --- | --- | --- |
| `Development: Sized` and its impl for `Collecting` | Closed open and trace request protocols in `development.lsrk` | K selects the operation. The caller owns the app and the collecting engine. |
| `Development::compiled` | `eod_compiled`, `eod_open_next` | K requests open admission of the envelope, resolution of admitted links, selection and a normal selected open in order. Origin owns the admitted plan and links, including paging. |
| `Development::compiled_selected` | `eod_compiled_selected` | K consumes the caller's existing selection without another admission and selects an ordinary development open. |
| `compiled_with_application` | `eod_compiled_with_application`, `eod_open_next` | K requests a directory copy, the default viewport and a mapped inner engine. K selects ordinary, account or authored construction from the opened plan's classification. Origin takes the selection, session and origin, checks the resulting engine and publishes it. |
| `Development::style_trace` | `eod_style_trace` | K starts the same trace protocol as the free function. The caller lends the engine exclusively for one call. |
| `application_style_trace` | `eod_application_style_trace`, `eod_trace_next`, `eod_compare` | K requests the development read, names the source, requests recompilation and compares encoded running plans. It owns the changed-source refusal and authorizes selection and the final style read only on equality. Origin publishes owed work after that read. |

The adapter carries typed dependency values between requests. Core engine
owns the plan and directory loan. Contract supplies the compiled map and
selection bytes. Style supplies ordered trace rows. K stops on dependency
failure and returns the original error. The adapter releases temporaries on
return and discards unpublished results on a trap. No retry cursor, work
budget or asynchronous storage belongs to this crate.

The first differential slice compares the encoded plans, including empty,
unequal-length and single-byte changes. The baseline workload will compare
pairs of equal and changed encodings with optimized Rust and K, alternating
order and retaining raw samples and process peak memory.
