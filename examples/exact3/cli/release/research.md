# Verification replay study

[observed] One positional test covers a single dash, host names,
an option and a decoded NUL. The [196 comparisons](verify-comparison.json)
also exercise negative zero, underflow, exponent overflow, a surrogate
pair, trailing whitespace, several apparent string suffixes and
rollback after a successful first command. All three K arms agreed.
Both exported result paths were checked against Rust. The Wasm run
also checks short loans and guards at output capacity. The 32 directed
faults all failed. A separate seeded generator matched 1,000,000
commands, 359,447 accepted, and 32,259 multi-claim documents.

[observed] The private packet cursor makes rollback a single assignment.
The typed Rust result already has strings and arrays. The K adapter
currently serializes it and scans the document more than once.
The base JSON cursor supports 127 nested containers. The provider
produces shallow, compact data. Arbitrary deeper Value inputs and
outputs beyond the u32 packet range remain outside the comparison.
Session verification and waiting are foreign calls. The adapter still
allocates the two temporary spans, final packet and Rust result rows.

## Paired cost

[observed] Each [18-triple run](oracle/verify-timing.json) rotates all
six orders of the original optimized helper, its second invocation and
the K adapter, three times. The Rust path uses the shipping functions
with the session calls outside the clock for both arms. Samples include
allocations and decoding. The paired median change and percentile 95%
interval use 10,000 bootstrap resamples. Time is the median per batch
in ms. RSS is the highest process peak in bytes.

| Work per batch | Rust | K adapter | Paired change | Rust RSS | K RSS |
|---|---:|---:|---:|---:|---:|
| 11,648 input commands | 1.601 | 1.899 | +23.48% [+6.29, +35.29] | 7,159,808 | 7,159,808 |
| 1,680 result documents | 0.876 | 4.560 | +323.29% [+174.92, +434.18] | 7,274,496 | 7,520,256 |

[observed] The second Rust run varied by +4.47% [−14.51, +20.36]
and +21.71% [−32.89, +71.78]. Keep Rust. These helper comparisons do
not establish the complete process cost or adoption parity.

[proposed] Profile conversion, the repeated key scans and string
allocation separately after integrating session results. Try a typed
loan from the session producer with argument slices and a cursor into
one bounded output. Keep the full-claim publication test. No language
change is needed for that trial. The lane disallows reviewers. The
three design seats remain open.

## Update decisions

[observed] The [provider comparison](update-comparison.json) includes
64 flag and environment combinations followed by 40 prescribed
completions. A trace assertion fails if the host gets a second request.
A long error forces the adapter to grow its result packet. The K tests
replay 156 requests and completions. The same assertions refused 32
directed changes to the selection, diagnostic and publication paths.

[observed] The separate live comparison parses all four inputs from
update_releases.rs. It calls the original handler through the public
operation table and the adapter with the same Request. The fourth
command uses an empty local origin with airgapped operation enabled.
After each pair the harness checks the returned values, exact messages,
diagnostics, next commands, artifacts and directory contents. A seeded
generator added one million offline requests with different flags and
trust-root paths. This varies argument combinations and paths. There
are only a few distinct refusal paths. It does not exercise online
catalog transport, installation or success with a real signed catalog.

[observed] Both arms of the [timing comparison](oracle/update-timing.json)
include host dispatch to the same instrumented providers. Environment
setup is outside the clock. Runs use the same rotating triples and
bootstrap method as verification. Times are median ms per batch and
RSS is peak bytes.

| Work per batch | Rust | K adapter | Paired change | Rust RSS | K RSS |
|---|---:|---:|---:|---:|---:|
| 4,096 invalid flags or offline | 2.164 | 4.507 | +87.38% [+46.59, +305.39] | 7,176,192 | 7,061,504 |
| 9,216 requests with origin | 11.160 | 26.276 | +87.65% [+40.39, +126.88] | 7,438,336 | 7,372,800 |

[observed] The Rust repeat differed by +49.23% [−12.98, +491.72]
and +23.21% [−43.77, +110.10]. Process noise is large. The observed
RSS differences do not establish a memory advantage. Keep Rust.

[proposed] Profile the second lookup of a known id by the Rust
constructor and the two environment reads on invalid requests. The
effect tags make retries explicit. A direct K producer for the success
record would avoid the remaining Rust serialization. Recheck the
client and catalog ports when those land. No new syntax is needed.
