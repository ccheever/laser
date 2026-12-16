# Vulkan adapter

K owns the preferred-device fold, selected-version bounds, full-width fence slot, terminal loss observation, Error::lost and modeled image sample and feature masks. Rust supplies the typed native results, provider calls and original candidate list. Only the version test without a live provider is replayed here.

Run `./check.sh` with the port environment sourced and RUST_TREE set to the
pinned checkout. See coverage.csv for the file boundaries and evidence.json
for the commands and observed counts. The Rust oracle here has 91 handwritten
lines, excluding the pinned sources, generated bindings and common harness.
The local Python staging code has 21 lines.

The pinned provider needs a live loader to open the required instance, enumerate its physical devices and recover a session. The Rust library excludes this host. Layer and confinement tests cover native calls and the shape of the original Rust sources, which a scalar decision replay cannot replace.

    cargo test --offline --locked --manifest-path gpu/Cargo.toml -p exact-gpu-vulkan --features runtime-creation --lib -- --list

## Native result ownership on compiler Update 6

The additional check compiles the unchanged native_result.rs as an oracle
and uses the K result types and renderer for the answer. The adapter
translates ABI words and lends storage. It has no diagnostic templates or
fallback. A skipped call returns no success bit and a replaced answer
flips the loss bit. Both must fail the real comparison. The K replay
includes every captured answer and short-storage controls. The joined
Wasm test checks the mutable buffer and guards a byte beyond its end.

The new files are shared/native_result.lsrk and adapter/reason.lsrk.
The existing worker code supplies ash result names and signed fallback.
The test-only Point variants occupy the same positions on every target.
The stored Refused range indexes a caller-owned byte arena. The backing
bytes must outlive the associated outcome. The runner also checks a
refusal longer than the bound for fixed messages.

## Runtime creation and retained instances

`runtime.lsrk` owns the request sequence of `with_provider`,
`checked_version` and `ReopenInstance::open`. Lend a zeroed 15-word row
to `gv_runtime` for one operation, retaining the row across replies. The
first word is both the input operation and the next host request. The
remaining words hold the capability token, validation flag, instance,
physical device, timeline flag, adapter, context, device, binding, trace
or version ceiling, destruction observation or selected version, output
length, boundary presence and raw injected result.

| Start | Host requests | Terminal answer |
|---|---|---|
| 0 | 1 open instance, 2 physical selection, 3 enumerate, 4 fences, 5 probe, 6 grant, 7 context, 8 device, 9 binding | 10 device and binding |
| 20 | 21 choose API version | 22 selected version |
| 30 | 31 retain instance and optional trace, 32 record destruction observation, 33 ask for fault, 37 count injection, 34 record returned fault, 35 open on retained instance | 36 new context |
| 38 | Repeat opening on the same retained instance | 36 new context |
| 39 | Release the retained instance and trace loans | 40 cleared identities |

A completion carries the failure flag, native code, value, optional
enumeration and borrowed reason bytes. Host identifiers are opaque u64s.
Provide 128 output bytes or the entire external error length, whichever
is larger. Status 11 returns an error and the exact byte count in word
12. A short loan or unknown operation returns zero. The caller must
keep the instance and trace alive until release, and must let the old
logical device go before requesting recovery.

The native oracle compiles the original method bodies with a scripted
instance and context. The loader, actual device and OS callbacks remain
host operations. The script compares each requested argument, including
the order of failure and cleanup, then replays the recorded responses
in K. It exercises full-width handle membership and an injected error
with a zero native code. It does not execute the ignored driver tests.
