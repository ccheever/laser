# Ibex dependency probes

## One remaining dependency per partial file

Line shares count the indicated inclusive regions of the pinned source
that still depend on the named capability, divided by the physical
file length in coverage.csv. They include control flow already tested
in K where it still calls the dependency. They are estimates of the
affected scope. They do not credit all other lines as complete.

| Source under js/ibex/src | Affected lines | Share | First missing capability | K witness |
|---|---|---:|---|---|
| actor.rs | 55-61,100-108,224-227 | 20/228 (8.8%) | Canonical WHATWG origin keys. One decomposed label changes both allow-list insertion and membership. | [actor.lsrk](actor.lsrk) |
| capsec.rs | 535-555,609-802,834-905 | 287/1040 (27.6%) | VM capability registry. Epoch action 3 requires revoking the same functions minted for this principal. | [capsec.lsrk](capsec.lsrk) |
| capsec_carriers.rs | 457-472,493-500 | 24/728 (3.3%) | WHATWG redirect resolution. A relative Location has to join the base and canonicalize the host before re-admission. | [capsec_carriers.lsrk](capsec_carriers.lsrk) |
| carrier.rs | 97-105,145-153 | 18/242 (7.4%) | Callable module execution. Invoke request 4 needs the verified export in a live Ibex realm. | [carrier.lsrk](carrier.lsrk) |
| carrier/local.rs | 183-216,218-260 | 77/268 (28.7%) | Resumable VM roots. A pending ticket needs its original exports and promise to survive a collection across polls. | [local.lsrk](local.lsrk) |
| host.rs | 357-413,464-481 | 75/618 (12.1%) | Live guest buffer storage. A checked byte range still needs a rooted, attached typed array or a new guest ArrayBuffer. | [host.lsrk](host.lsrk) |
| intl.rs | 60-68,106-115,361-434 | 93/769 (12.1%) | ICU date formatting. Style 4 selects short format. The vendored catalogue has no date formatter for the resulting locale and epoch. | [intl.lsrk](intl.lsrk) |
| lib.rs | 555-577,612-732,848-1052 | 349/1444 (24.2%) | Executable realm snapshots. Capture action 1 needs a tracing VM to copy, reset and execute the compiled realm. | [lib.lsrk](lib.lsrk) |
| runtime.rs | 47-49,60-77,85-87,90-111 | 46/112 (41.1%) | Engine implementation for the dispatcher. The real vendored ja_step requests operation 3 for an empty argument list. It consumes a result supplied by the engine. | [runtime.lsrk](runtime.lsrk) |
| turn_host.rs | 143-196 | 54/197 (27.4%) | VM microtask queue. Pump step 2 inspects a live promise after draining the same realm. | [turn_host.lsrk](turn_host.lsrk) |
| web_events.rs | 305-337,401-482,580-636 | 172/831 (20.7%) | GC-traced event records. Abort action 8 needs the actual listener objects and their rooted callback receivers. | [web_events.lsrk](web_events.lsrk) |
| wire.rs | 259-292,456-573,804-1057 | 406/1475 (27.5%) | Guest value storage. Action 2 needs a movable root before the next argument. Further decoding and reply traversal use the same heap. | [wire.lsrk](wire.lsrk) |

Run `python3 repro/check.py` and `python3 repro/reference.py` from the
crate after setting LASER, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE. The K probes use the same joined functions
and exercise the boundary before the missing dependency. The API probe
uses the vendored dispatcher. Ten show the operation still needed, two
pin an observed wrong result. No undefined call is used as evidence.
The compiler accepts these programs. The absent implementations are
dependency gaps. Numeric handles describe VM objects and cannot execute
their methods. The complete command output for the K probes was

```
12 boundary witnesses ['native-o3', 'native-asan-ubsan', 'pilot']
```

For the letter e followed by U+0301 in the first label of example.com,
the stock Rust carrier reports `xn--xample-9ua.com` and a joined
`https://xn--xample-9ua.com/`. The Rust probe reports
`test capsec_carriers::ibx_origin_reference ... ok`. The unchanged
grants snapshot produces `xn--example-tge.com` in K. A successful
witness pins that mismatch. Do not deploy the experimental grant check.
Additional work remains to own the ledger keys, full shape graph and
bytecode verifier. Declaring Rust VM calls to be platform I/O would
hide those costs and ownership obligations.
