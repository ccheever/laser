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
