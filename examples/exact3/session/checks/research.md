# Session assertions

## Measurement rule

Measure failure reply construction over all eight variants with names
source/0/ through source/7/. Each side constructs, consumes and drops an
owned UTF-8 message. Use optimized Cargo and release K, same process and
host, alternating first side, 20,000 repetitions per sample, two warmups,
eleven pairs. A second Rust run measures noise. Compare medians and
paired quartiles. Measure separate process peak RSS over 200,000 rounds.
K timings include the ABI, a fresh output loan and conversion back to a
String. No adoption or integrated throughput claim follows from this.

## Failure messages

The linked Rust example used the test fixture names and generated
other names with a fixed seed. All eight categories and both destination
lengths per vector agreed. Partial bytes after a refusal are scratch.
The interface uses u32 indices and an i64 result so capacity and an
unknown category have separate negative statuses. Rust still builds
the typed reply and owns the table at this checkpoint.

## Request projection

[observed] The first portable pass through the shared body and error
readers passed 290 tests per arm and on wasm32, including 276 saved Rust
vectors. Lean approved 291 sites and retained 330 per target. The six
output words keep key, sibling and scalar metadata in one read. Asking
for every member by index would restart the shared reader at the first
child each time. Only the first child needs that operation.

[observed] The previous Rust overlay converted prefixed unsupported
errors to the static unprefixed Error variant. A value such as
`1e9223372036854775808` cannot match either static string after that
prefix. The new bridge keeps the owned message for parse_expected.
The differential probe compares this case and growth on a wide array.
