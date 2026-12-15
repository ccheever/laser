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
