# Session transport

The interface follows [the session plan](../PLAN.md). Coverage tracks what
has landed. The unit of serialization is a single borrowed client line.
Raw Unix paths are bytes. API strings cross the boundary as UTF-8.

| Rust | K | State and lifetime |
|---|---|---|
| socket, socket_at | ses_socket, ses_directory | K chooses canonical or original input and writes a temporary-directory socket path |
| id, default_dir | ses_id, ses_default_dir | K hashes canonical bytes and retains the original app spelling for the directory |
| under_session_root | ses_under_root | K compares components, requesting a resolved fallback only on a miss |
| ignore_session_root | ses_ignore | K requests exclusive creation, write and release |
| canonical_destination | ses_destination | K retries shorter prefixes and applies the remaining components in order |
| Client, Line, connect, over | SesClient, ses_client_attach, ses_client_detach | K controls stream acquisition and retirement. Host owns OS descriptors and the buffered reader |
| call | ses_client_call, ses_client_reply | K spends one sequence before sending. A mismatched success cannot publish. A refused reply can still publish its nonempty checkpoint |
| checkpoint, refusals | ses_client_checkpoint, ses_client_refusal | K owns the current bytes and ordered error ranges until detach. Callers receive independent copies |
| ask, verdict, work, outstanding | ses_client_pick | K selects a result or records a refusal and chooses the fallback |
| Engine::Capability, info, deliver | ses_client_info, ses_client_pick | Engine API owns CapabilityInfo. Transport passes a value copy and asks for a verdict |
| post, run, resize, refuse, acknowledge | ses_client_pick | Engine owns events and presentation. Only run defaults to Idle |
| sync | ses_client_pick | Return Answered or a verdict |
| take_work, take_cancelled, turns, url | ses_client_pick | Transfer matching payloads or return empty values |
| take_revision, open | ses_client_pick, ses_client_message | Preserve nested results. K chooses the refusal detail and recovery |

The host performs synchronous filesystem and socket operations. Session API
owns send and receive, typed payloads, and wire errors. No stream state
crosses clients. Release acquired handles on failed clone or detach.
The Rust test files stay unchanged. The lease registry belongs to session/host.

Run `./check.sh` with the compiler, Lean checker, pins, Rust tree and scratch
directories from the port environment. `./check.sh bench` measures socket
name derivation on absent Unix paths. Alternate optimized Rust and K runs,
check every result, record elapsed time and peak resident memory, and draw
no parity conclusion from shared-machine samples.
