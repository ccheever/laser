# Engine cost study

## Upper median

The first slice consumes a u64 vector and heap-selects its upper middle
element, including even lengths. The maximum remaining heap element is
the answer after removing floor((n-1)/2) maxima. The input loan doubles
as the heap. Rust uses sort_unstable. Both consume one disposable Vec.
The benchmark measures nine samples per call over 10,000 iterations,
alternating order for nine measured pairs after a warmup. A second Rust
run tracks noise. Include clone, result check and release costs, exclude
building and process launch. Report the median of paired ratios and their
range. This baseline cannot justify replacing shipping Rust.

## Environment

The full workspace requires an offline checkout of ibex3 even though
neither tested package uses it. The isolated Cargo.lock was pruned from
the pinned lock with offline cargo metadata. The two manifests now find
their path dependencies in the supplied tree. The original crate bodies,
fixtures and tests remain in the oracle. Native tests use the installed
26 SDK if present because lld 21 rejects the 27 SDK text stubs.

The first 12 Rust cases agree on the three native test paths and Wasm.
Stopping the heap removal one step early fails eight. Lean approved
13 of 25 sites. The first vector executable linked the debug rlib
directly while the example build was pending. A dependent test build
needed two additional fixture links for core-link and tools.

## Host effects

The resident protocol keeps 47 u64 words in a loan behind the host lock.
K decides class, alignment, refill, link changes, reuse, copy length, wiring
and witness reset. The host operates on raw addresses only in response.
A null slab result leaves both cursors alone. The original allocation test
passes against the K adapter in isolation. Real page aging and failed
mlock cannot be controlled here. The process counter still requires the
macOS call, clock and a Rust closure. Two synthetic tests cover refusal
and the state that cannot be inspected through those APIs. The joined
median, counter and allocator library has 53 approved and 20 residual sites.

## Drives and fixture

The API model supplies verdict numbers. Scene's existing standalone
snapshot accepts only Node and Text, so the adapter borrows real engine
revisions and the engine's own Rust Snapshot for all other side tables.
K builds the distinct set of keys from tagged descriptors. A single K
schedule drives setup, phase delimiters, requests, blocked takes and the
final read. The engine retains its generic capabilities in the host.
K builds the list JSON including the all-changed variant. Base snapshot
002 supplies decimal conversion and UTF-8 scalar decoding. The fixed
Contract CLI compile entry is untouched in the shared port. fixture.lsrk
specializes that input to lowered pools and logical rows, including
the fixture bytecode and schema identities from the pin. K emits each
Format 7 field and directory at runtime. This stand-in cannot compile
another contract. The output matches all 1,581 bytes from core-cost.
A generic Contract driver should replace it. No code generator or
Rust tree participates in building this K library.

The first debug integration ran 12 passing cases, 3 failing fixture
assertions and 10 ignored. A missed test helper (press) was restored
as two requests before the test ran. The release reference already fails
the same three assertions and seeded_blocking_acceptance. See REPORT.md
in the lane root for the full gate result.
