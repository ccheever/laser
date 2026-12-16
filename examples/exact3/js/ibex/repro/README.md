# Ibex dependency probes

## One remaining dependency per partial file

Line shares count the indicated inclusive regions of the pinned source
that still depend on the named capability, divided by the physical
wc -l count in coverage.csv. They include control flow already tested
in K where it still calls the dependency. They are estimates of the
affected scope. They do not credit all other lines as complete.

| Source under js/ibex/src | Affected lines | Share | First missing capability | K witness |
|---|---|---:|---|---|
| actor.rs | 51-54,86-88,113-148 | 43/227 (18.9%) | Executable actor realm. Accepted epoch 5 needs an engine turn to determine entropy use, guest faults and reply bytes. | [actor.lsrk](actor.lsrk) |
| capsec.rs | 535-555,609-802,834-905 | 287/1039 (27.6%) | VM capability registry. Epoch action 3 requires revoking the same functions minted for this principal. | [capsec.lsrk](capsec.lsrk) |
| capsec_carriers.rs | 457-472,493-500 | 24/727 (3.3%) | WHATWG redirect resolution. A relative Location has to join the base and canonicalize the host before re-admission. | [capsec_carriers.lsrk](capsec_carriers.lsrk) |
| carrier.rs | 97-105,145-153 | 18/241 (7.5%) | Callable module execution. Invoke request 4 needs the verified export in a live Ibex realm. | [carrier.lsrk](carrier.lsrk) |
| carrier/local.rs | 183-216,218-260 | 77/267 (28.8%) | Resumable VM roots. A pending ticket needs its original exports and promise to survive a collection across polls. | [local.lsrk](local.lsrk) |
| host.rs | 357-413,464-481 | 75/617 (12.2%) | Live guest buffer storage. A checked byte range still needs a rooted, attached typed array or a new guest ArrayBuffer. | [host.lsrk](host.lsrk) |
| intl.rs | 250-267,361-434,477-575,703-768 | 257/768 (33.5%) | Guest formatter callbacks. A date argument can invoke getTime, throw or collect. The catalogue now has a K date formatter but cannot supply the JS receiver and live callback roots. | [intl.lsrk](intl.lsrk) |
| lib.rs | 555-577,612-732,848-1052 | 349/1443 (24.2%) | Executable realm snapshots. Capture action 1 needs a tracing VM to copy, reset and execute the compiled realm. | [lib.lsrk](lib.lsrk) |
| runtime.rs | 47-49,60-77,85-87,90-111 | 46/111 (41.4%) | Engine implementation for the dispatcher. The real vendored ja_step requests operation 3 for an empty argument list. It consumes a result supplied by the engine. | [runtime.lsrk](runtime.lsrk) |
| turn_host.rs | 143-196 | 54/196 (27.6%) | VM microtask queue. Pump step 2 inspects a live promise after draining the same realm. | [turn_host.lsrk](turn_host.lsrk) |
| web_events.rs | 305-337,401-482,580-636 | 172/830 (20.7%) | GC-traced event records. Abort action 8 needs the actual listener objects and their rooted callback receivers. | [web_events.lsrk](web_events.lsrk) |
| wire.rs | 259-292,456-573,804-1057 | 406/1474 (27.5%) | Guest value storage. Action 2 needs a movable root before the next argument. Further decoding and reply traversal use the same heap. | [wire.lsrk](wire.lsrk) |

Run `python3 repro/check.py` and `python3 repro/reference.py` from the
crate after setting LASER, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE. The K probes use the same joined functions
and exercise the boundary before the missing dependency. The API probe
uses the vendored dispatcher. Each witness reaches the outstanding operation or its input.
A separate assertion checks the previously divergent URL. No undefined call is used as evidence.
The compiler accepts these programs. The absent implementations are
dependency gaps. Numeric handles describe VM objects and cannot execute
their methods. The complete command output for the K probes was

```
15 boundary witnesses ['native-o3', 'native-asan-ubsan', 'pilot']
```

For the letter e followed by U+0301 in the first label of example.com,
the stock Rust carrier reports `xn--xample-9ua.com` and a joined
`https://xn--xample-9ua.com/`. The Rust probe reports
`test capsec_carriers::ibx_origin_reference ... ok`. The refreshed
grants snapshot now produces the same key in K. The original result
was `xn--example-tge.com`. Turning a relative Location into a complete
URL still calls Rust url::Url::join. The witness checks that K requests
the follow and recognizes the resulting host. It does not implement
the join.
K owns ledger key lookup. Remaining work includes the full shape graph and
bytecode verifier. Declaring Rust VM calls to be platform I/O would
hide those costs and ownership obligations.

## Test files missing full replay

| Rust test under js/ibex | Lines without full replay | Required operation | K witness |
|---|---:|---|---|
| src/tests.rs | 1236 | ibex_vm realm snapshots and pooled roots | [lib.lsrk](repro/lib.lsrk) |
| tests/burst_and_pay_for_use.rs | 1222 | ibex_vm execution profiles for burst calls | [lib.lsrk](repro/lib.lsrk) |
| tests/capsec_phase_b.rs | 1173 | ibex_vm provider registration and revocation | [capsec.lsrk](repro/capsec.lsrk) |
| tests/carrier_direct_bytes.rs | 473 | ibex_vm execution of verified app exports | [carrier.lsrk](repro/carrier.lsrk) |
| tests/conformance_1209.rs | 178 | ibex_vm execution of actor turns | [actor.lsrk](repro/actor.lsrk) |
| tests/fault_locations.rs | 411 | ibex_bc instruction offsets and fault frames from execution | [ibc.lsrk](repro/ibc.lsrk) |
| tests/host_copies.rs | 349 | ibex_vm backing store allocation tracing | [host.lsrk](repro/host.lsrk) |
| tests/ibc_fuzz.rs | 604 | ibex_bc binary verification | [ibc.lsrk](repro/ibc.lsrk) |
| tests/ota_fuzz_and_profiles.rs | 893 | ibex_vm installation of resolved profile capabilities | [capsec.lsrk](repro/capsec.lsrk) |
| tests/pair_c_and_containment.rs | 1265 | ibex_vm realm rollback after a fault | [lib.lsrk](repro/lib.lsrk) |
| tests/sdk_matrix/burst.rs | 258 | ibex_vm reset between SDK calls | [lib.lsrk](repro/lib.lsrk) |
| tests/sdk_matrix/ledger.rs | 216 | ibex_vm accounting of SDK turns | [actor.lsrk](repro/actor.lsrk) |
| tests/sdk_matrix/replay.rs | 357 | ibex_vm replay of SDK modules | [actor.lsrk](repro/actor.lsrk) |
| tests/sdk_matrix/turn_host.rs | 192 | ibex_vm host loan across microtask drains | [turn_host.lsrk](repro/turn_host.lsrk) |
| tests/sdk_matrix_15.rs | 727 | SDK module execution including unavailable S2_BUNDLES | [actor.lsrk](repro/actor.lsrk) |
| tests/slab_wire.rs | 115 | ibex_seam::TypedSlab view of native and web writers outside the Ibex crate | [slab.lsrk](repro/slab.lsrk) |
| tests/web_events_and_bounds.rs | 1239 | ibex_vm traced listener objects and guest callbacks | [web_events.lsrk](repro/web_events.lsrk) |

Each count covers the full test file whose inputs lack a complete K
replay. It does not count lines executed on the host or estimate the
size of a compiler change. Several files share one dependency witness.
The IBC probe computes an extent from an invalid zero-filled input
to show why an earlier verifier is required. The slab probe checks
the actual UTF-8 cell from the cross-writer test. That test calls
ibex_seam and exact-js-value directly and never enters the Ibex adapter.
The value lane's existing K slab code does not supply this native consumer.

## Update 7 on 3214567e49

The fixed-record loan now compiles with one of one checks deleted.
The original label_rows.lsrk passes one test in all three arms of
`python3 repro/check.py`. The 15 earlier witnesses also pass.
The first attempt still called ibx_local_ticket with the old flat
storage and produced `ibx_local_ticket mutates rows. Use edit rows:`.
The revised local witness lends one initialized IbxPending row and
checks both the live bit and ticket before waiting for the guest.

The two other small programs below still produce the quoted errors.
An immutable view of an editable slice of records and a stored operation
remain distinct from the local fixed array loan. Typed row storage
does not provide the guest promise or its collector roots.

## Friction during the storage pass on update 6

The following are three intentionally rejected inputs on compiler
`335a4d45`. Run `$LASER check repro/limits/label_rows.lsrk` and the
corresponding command for each of the other two files. Keep them
outside the directory of passing probes.

* [label_rows.lsrk](limits/label_rows.lsrk) comes from the
  timer labels in actor.rs. I wanted to edit local fixed records in
  the same K test as the byte pool. The compiler returned
  ``[LSR0107] Error line 13:2 (246..290): unknown method `as_mut_slice` for this receiver``.
  I passed initialized rows into K at the native and Wasm boundaries.
  The K test covers the packed bytes separately.
* [lookup.lsrk](limits/lookup.lsrk) comes from the budget and
  signature maps in capsec.rs and runtime.rs. I wanted a read loan
  ending before insertion. The compiler returned
  ``[LSR0105] Error line 11:2 (185..206): argument `rows` of `first`: expected `SlabView[Entry]`, found `Slice[Entry]` ``.
  The index uses two calls around the host's backing allocation.
  K does the search and row movement.
* [callback.lsrk](limits/callback.lsrk) comes from stored listeners
  in web_events.rs. The compiler returned
  `K line 2: expected one typed field per line`. A named operation
  parameter works for the closed comparator. Saving a captured VM
  function across collections additionally needs a traced root with
  explicit removal. The VM still holds those roots. For the closed
  host and Intl tables K chooses names and tags.

The compiler diagnostics describe three specific operations. They do
not explain the whole size of the outstanding VM or URL dependencies.
The Rust line estimates above refer to those dependencies.
