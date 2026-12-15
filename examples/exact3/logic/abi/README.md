# exact-logic-abi in Laser K

The ABI has two distinct entry points for opcode 5. Dispatch treats it as an overlay. Draw treats it as a canvas request. All text enters as UTF-8 bytes. Scalars have fixed widths and floating values travel as raw bits.

## Interface and ownership

The table describes the target interface. See coverage.csv for what has passed.

| Rust item | K counterpart | State and publication |
|---|---|---|
| ABI, MAX_MESSAGE | LABI_VERSION, LABI_MAX | K constants, mirrored in the Rust type interface |
| metadata_request, activate_request | labi_header, labi_encode | K writes version and operation |
| bind_request | labi_encode | K length-prefixes an opaque plan |
| call_request | labi_call, labi_outcome, labi_turn | Borrow the store snapshot and socket turn. K selects the operation and orders fields |
| overlay_request | labi_overlay | K orders the answer, write arguments and optional replies |
| metadata_reply, unit_reply | labi_decode, labi_result | K checks kind, fields and end before publication |
| call_reply | labi_effects, labi_result, labi_decode | K validates the full effect batch and orders host Store requests. A Store failure stops subsequent requests |
| overlay_reply | labi_decode | K separates absent, present, unavailable, unknown and malformed replies |
| Session, Session::new, Session::output, Session::dispatch | labi_decode, labi_encode, labi_publish | One session per data source. K selects the callback and constructs its reply. Replace the last output on success only |
| draw module, draw::draw_request, draw::read_draw_reply | labi_draw, labi_lists | Borrow arguments and frame, return owned wire bytes or decoded lists |
| draw::Recorders, Default | LabiRecorders | One context handle per live canvas. K selects, reuses, resets or removes a slot |
| Session::draw | labi_draw, labi_lists, labi_publish | Draw callbacks use the selected context. Retirement has no callback |
| export!, exact_logic_stateless, exact_logic_abi | labi_export | K selects version and state declaration |
| exact_logic_create, exact_logic_destroy | Session lifetime and labi_export | Foreign pointer box owns the callback instance and its K state |
| exact_logic_alloc, exact_logic_dealloc | labi_export | K admits the byte loan. The exporting module owns paired pointer allocation and release |
| exact_logic_call, exact_logic_output, exact_logic_output_len | labi_export, labi_publish | Check pointers and byte limit before borrowing. The last output loan ends at replacement or destruction |
| export_draw!, exact_logic_draw | labi_export, LabiRecorders, labi_draw | Session-thread context handles, same output loan as dispatch |

The adapter translates between Rust types and K scalar fields and byte spans. It must invoke the external DataSource, Store, Plan and Context2d APIs and present Rust-owned return types. No pointer is retained by a codec call. An unexpected trap discards the candidate. There is no suspended job or credit protocol.

## Checks

Set RUST_TREE to the pinned Exact3 checkout and provide LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR and LASER_CACHE_DIR. Run `./check.sh` here. Run `./check.sh bench` for paired optimized samples. The initial benchmark is a bind request with a 4096-byte payload, including output construction and checks on both sides. Compare elapsed time for equal iteration counts after warmup and retain raw samples and allocation costs.
