# Apple transport

Experimental interface. Names omit exact_carrier_. Check coverage before use.

| Rust | K counterpart and owner |
|---|---|
| select, archive, carrier_bindings, byte_specimens | at_build controls file operations and arguments, at_binding writes declarations and aliases, at_specimen orders builds. The tool owns Swift execution. |
| lib reexports, exact_links_requests, exact_links_requests_account, transport::select | at_link chooses the registry operation. The session owns the registry. |
| body_ceiling, poll, release, ticket, url, method, request_body, header_count, header_name, header_value | at_poll orders callbacks. The loader lends fields until request release. |
| response, header, body, failure, deliver | at_reply dispatches by tag. The host holds opaque capabilities and transfers the reply once. |
| open_kept, take_kept, free_bytes | at_kept selects URL and image handling. The caller frees a transferred image. |
| launch_requests | at_launch filters methods and at_pair builds NUL-delimited headers for the callback. |
| request_debug, debug_free, state | Debug bridge exports live in tests/bridge.rs. This file implements calls and contains no test cases. |

Run `./check.sh` or `./check.sh bench` with the pinned port environment and RUST_TREE. Both record timings. Use `./check.sh k` for the portable suite. The archive comparison includes the unmodified build module with test doubles for its parent. The probe runs 144 combinations of calls, headers and selection inputs. See evidence.json for physical adapter and harness line counts, commands and results. The build mutations use `kmutate build.lsrk --root . --run './check.sh sample'`.
