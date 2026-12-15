# Checkpoints and cost readings

This group contains only Rust test files. Its reference programs,
fixtures, instruction bound, noise budget, awaited table and seeded
defects stay in Rust. The production block code exercised here comes
from the preceding groups. In addition, K evaluates the individual
readings from which the fixtures derive their verdicts.

Run `./bounds/check.sh` for the differential, forced checks, production
link, ordinary block and parity suites, bypass tests and an ordered
comparison of all 15 tree traces. The Rust fixture selects arm64 macOS
at compile time. Elsewhere the check can replay the captured packets
but cannot claim a new measurement or checkpoint run.

Run `./bounds/check.sh readings` **alone** on an arm64 Mac with process
instruction counters. This uses Cargo release and a single test thread
for the original ignored tests, including the cold child processes.
It writes `readings.json` and returns failure if either suite fails.
The two log files are under the check's build directory. Do not use
the relative speeds of the two programs as a substitute for either
one's absolute instruction bound.

## Ownership and evidence

The host supplies the counter and keeps each sample's instruction,
system-time and allocation fields. The K entry `lb_cost_call` takes
a 256-byte request and 16 writable words. It finds the bracket's minimum
system time across up to nine passes and checks the allowance product
before subtracting it. A crossing on every raw reading is unresolved
even if the allowance brings every adjusted cost inside the bound.
The result includes masks for disturbed, raw, adjusted and witnessed
readings, quiet quorum, raw resolution, count carried by the kernel,
cheapest undisturbed and largest adjusted count, selected cost and
crossing allowance, and raw crossing count. Invalid widths, ordinals,
witnesses and arithmetic overflow return false.

The original Rust methods supply expected values in the recorder.
A second run observes the fixture calls and checks the K entry at
runtime. An independent copy runs the original test sources without
these observations. The extra trace driver records tree, pass boundary,
poll kind, solver and question, node index and generation, shaping ticket,
transaction and cleanup order. It compares every byte, then retains
counts and digests. The measurement run uses neither the trace driver
nor the band-call logging used to establish coverage.

An extra release pass drives the original 13-tree comparison through
its full input set. The gate compares each serialized tree, receipt
and charge count with its counterpart at the same budget. Differences
between budgets on the Rust reference are recorded separately. See
[observed failures](observed-failures.txt) for the original failures
and the digest of each full measurement log.
