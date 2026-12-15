# Build study

The probe supplies a nonblocking stream returning WouldBlock and an
identity body decoder to the real poll_read. It checks the first frame,
the close decision, and the separate inner frame checks. Lengths around
32 MiB and u32::MAX need only the four-byte prefix. The comparison uses
the original supervisor path functions and embed parser and extracts the
post-scan validation verbatim. It checks the ordered refusal class and
all combinations of the four relevant switches. The scanner is absent.

The compiler rejected the reserved name out with LSR0002
on the first attempt. Renaming that parameter to output resolved it.
Six tests passed on each arm and Node. Four linked calls compared a
million cases each. Five targeted faults and four bypasses were caught.
The first sample reported `39 refused, 0 timed out, 1 SURVIVED` for
a four-byte equality. Added an empty frame with exactly its prefix.
The repeat refused all 40 mutations.

## Owned bytes on compiler update 6

Measure the receive step after the header is decoded. Compare the
two original payload expressions from ipc.rs with the new K call
through the production argument adapter. Use 100,000 calls of 64 bytes,
8,192 of 4 KiB and 512 of 64 KiB. Each workload rotates between both
parts, kernel only, plan only and bytecode only. Include allocations,
copies and dropping the outputs. Exclude input generation, header JSON,
socket I/O and process launch. Verify every distinct result before
timing, retain checksums, and rotate Rust, repeated Rust and K in nine
triples. Compare median elapsed time and peak child RSS. Report the
paired range. A faster median on one size cannot establish parity for
the application or any other size.

Run `./check.sh payload-bench` from the crate root to regenerate
[bench.csv](bench.csv). The uninstrumented Rust binary links a release
K archive containing payload, artifact and text. Both arms use the
same input, mode sequence, output type, black box and checksum.

| Bytes | Calls | Rust ms | Rust repeat ms | K ms | Paired K / Rust range |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 64 | 100,000 | 6.106 | 5.641 | 33.807 | 4.56–6.71 |
| 4,096 | 8,192 | 1.710 | 1.744 | 73.566 | 31.48–64.55 |
| 65,536 | 512 | 1.287 | 1.238 | 86.773 | 59.31–112.24 |

Every trial reported peak RSS of 14,155,776 bytes. The process high
water mark does not resolve allocations at these sizes. K was slower
in every pair. The call allocates a contiguous destination, copies
input bytes individually into a byte arena, allocates descriptor rows,
copies the bytes out, then splits the destination for Rust consumers.
The original Rust expressions copy subslices directly into their final
vectors. This comparison does not separate allocation, bounds checks,
per-byte transfer or ABI overhead. It is an isolated receive workload.
A future experiment could keep a K consumer on the other side of the
payload transfer and measure how many copies it removes.

The first sample of payload.lsrk gave `39 refused, 0 timed out, 1 SURVIVED`.
With a reservation equal to the full input, the artifact failure branch
was unreachable. The reservation is now explicit. A two-byte bundle
with only one byte reserved fails on the bytecode allocation after
staging the plan. Neither length nor the first output byte changes.
The repeat refused all 40. An overflowing sum returns a distinct K
error. The adapter raises the debug Rust overflow panic for that case.
The generated Rust comparisons avoid arithmetic overflow. Release-mode
wrapping behavior has no differential claim here.
