# Executable launch

The sibling tool harness compiles dev_preflight.rs, tui.rs and session.rs
verbatim. Separate processes receive the same arguments and environment.
The test child reports its executable and arguments and exits 37. The
session provider double checks installed handlers, records join and
returns a deterministic startup result. A read-only stdout descriptor
exercises publication failure. Compare the exact stdout, stderr and
status. The separate joined Cargo runner uses real session providers.

The host keeps the process handle, carrier closures and paths. K
decides each probe, the tool arguments, which startup response to
publish, whether to flush or join and the terminal code. The
continuation takes a four-word loan. The existing lossy conversion
handles an invalid byte in an executable's displayed path. No new
compiler capability was required. Session tests use a local stand-in at
the foreign call only. The adapter retains no mock on the real path.

## Static web

The Rust parser body is extracted without edits. The test process
uses matching field types for Build and EmbedBuild. The CLI adapter
uses the actual provider. The fixed examples and 100,000 generated
lists compare every option and complete error text. Compact JSON
and terminal text matched on 48 envelopes each. The writer uses the
process serializer and the diagnostic provider.

## Cost

The [raw observations](oracle/launch-timing.json) have 15 alternating
triples per workload. Intervals use 10,000 paired bootstrap draws.
Session and tool times include process startup and use the test
carrier and test executable. The parser measures 5,000 in-process
calls including conversion to a common result for comparison. It
covers an embedded memory history with an element and development
mode. RSS is the highest fresh process reading in bytes.

| Input | Rust µs | Adapter µs | Paired % [95% interval] | Control % [95% interval] | Peak RSS Rust / adapter |
|---|---:|---:|---|---|---|
| session | 12914.917 | 15805.875 | +15.1 [-1.3, +60.3] | +31.0 [-14.8, +40.3] | 2,555,904 / 2,588,672 |
| tool | 32554.667 | 22611.791 | -28.7 [-37.8, -15.5] | +5.6 [-19.1, +28.8] | 2,605,056 / 2,588,672 |
| web | 0.360 | 0.775 | +106.5 [+73.1, +154.4] | -13.8 [-34.2, +3.0] | 2,736,128 / 2,768,896 |

The parser regressed. This includes constructing the line and copying
option words. The child path was faster in this sample, although
startup noise is substantial. The session interval includes regressions.
Preserve Rust. Profile conversion separately from parsing during tuning.

Sibling search initially refused 38 of 40 changes. An empty path
with space just before and at the prefix caught both guard changes.
Session refused all 40. Static web initially refused 38 of 40.
Failed UTF-8 decoding and malformed word starts caught both remaining
changes. The first Wasm test build rejected the 406,400-byte local
frame in the test printer. Lending the diagnostic slabs from linear
memory kept every comparison intact.

## Entry point

The [startup comparison](oracle/entry_compare.py) compiles the original
main body and its replacement with the same parser and stand-ins for
downstream calls. All 103 paired processes agreed on status, output and
the recorded call trace. The first browser inputs omitted the URL and
missed the browser call. The current test requires all three installation
modes in the observed traces. The joined build uses real providers.

The [startup samples](oracle/entry-timing.json) use open web / with a
local installer double and the same 15-triple design. Median times
were 25.982 ms Rust and 24.456 ms K. The paired median was -34.8%
with a 95% interval of -62.1% to +32.5%. The control was -21.4%
[-57.4%, +39.7%]. Peak RSS was 8,257,536 bytes for Rust and
8,224,768 for K. Startup time remains unresolved.

The printer initially refused 25 of 40 seeded changes. Short buffers,
invalid diagnostics and malformed offsets raised that to 39. The
entry point refused 39 of 40. Both remaining changes are equivalent
on the stated domains. See ../mutation-survivors.tsv. No new syntax
was needed for the entry state machine.
