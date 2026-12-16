# Agent manifest and tool faces

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

## Measurement plan

[observed] The inherited partial row names the Rust retry checkpoint
and web materialization. The shared tool batch can stage unpublished
edits as in LLP 0041#language-priorities-for-the-next-ports. Keep u32
indices per LLP 0041.004#why-reopen-this. Check exact values, error text,
prefixes on failure and retries independently of Lean.

[inferred] Measure the four-tool notes fixture from the integration
test. Time face digest, manifest construction, public web projection
and the combined construction plus projection on optimized stock Rust
and K through the adapter. Include output destruction and transport.
Alternate order, repeat Rust as a noise control, record peak resident
memory in isolated processes and retain raw pairs. Use the median of
paired percentage changes and a 95% bootstrap interval. Require the
upper bound below zero beyond noise on each workload before considering
replacement. Keep shipping Rust on a regression or uncertainty.

## Publication and reuse

[observed] The plan-analysis scan uses the lead's vendored plan, code
and analysis modules via oracle/scans.py. The lead supplies base text,
JSON, numeric spelling, SHA-256, hex and the paths group's exact JSON
error formatting. No private external dependency implementation was
needed. The adapter flattens existing Rust values without serde derives.
K decodes raw face bytes. Rust supplies initialized backing and copies
the returned records for the public Rust types.

[observed] The shared tool row holds offsets, including the offset of
the name node. The lookup key is that handle. Distinct same-text tools
remain distinct. Retaining the arena across a resize of borrowed storage
would complicate lifetime reasoning. Each append extracts its pending
row locally, then the consumers rebuild a batch for their current loan.
The public web writer follows schema references and copies complete
subtrees in input order. It uses the same blank digest convention as
the plan writer.

[inferred] Repeated extraction and conversion are candidates for a later
integrated profile. A K caller can already reuse a batch within one loan.
Keep the existing language. There is no new syntax or compiler proposal
to take to a sub-RFC. The lane forbids independent reviewers and remote
commands. Astra 6.3, Fable and Neon seats remain open.

## Correctness and authoring

[observed] On the pinned arm64 host, the 12 individual Lean verifies
approved 577 sites and retained 762 runtime checks. This excludes
repeated dependencies in the library builds. No per-module approval
count fell from the preceding group evidence. The native test driver
reports every named test and all three arms. The nine suites also ran
on Wasm. The oracle reproduced all 302 transcript rows including nine
refused manifests. The four seeded sweeps each ran a million inputs.
The face sweep checks canonical text, type spelling, signature and hash
per input. The reader matched 490,066 errors, including 92,697 invalid
UTF-8 inputs. The bytecode sweep included 129,016 sends. The manifest
sweep matched 250,094 errors and included 499,840 send cases.

[observed] The first mutation pass exposed two gaps. The checks now
truncate the plan directory and the final tool, and pass five face
words where even a root needs six. Both changes to those refusals
failed the rerun. Short output attempts now assert all five published
cursor words before retry. The web test checks the full selected
manifest body, including rebased nested objects, and every incomplete
output node. The final samples rejected 454 of 475 faults with zero
timeouts. See [the ledger](mutation-survivors.tsv) for the other 21.
These are sampled mutations. Unsampled changes remain a risk.

[observed] The compiler required explicit imports of CliToolBatch even
where the local binding inferred its type. Counted loops together in
replay helpers failed Lean cutpoint checks. Explicit while cursors
worked. Wasm's arena layout disallowed a stack override, so the replay
now uses smaller fixture buffers sized against the same vectors. The
first reduced signature loan failed fixture 29. Restoring the original
face buffers fixed it. Production uses dynamic loans throughout.

## Timing and memory

[observed] [Raw pairs and tool identities](benchmark.json) come from
./check.sh bench. The stock crate is the optimized Rust comparator.
Both paths use the same compiled plan and face stamps. The web timing
starts with a built manifest. The integrated timing starts with the plan
and drops both records. Each pair times 400 digests or 40 calls on the
other paths. The interval resamples 21 pairs 10,000 times. Delta is the
median of the individual K/Rust ratios minus one. The separate time
medians can therefore differ in sign from the paired statistic.

| Notes workload | Rust µs | K µs | Paired change | 95% interval | Median absolute Rust control | Median process peak MiB, Rust / K |
|---|---:|---:|---:|---:|---:|---:|
| First face digest | 4.44 | 3.30 | −27.7% | −29.7 to −25.7% | 1.8% | 9.02 / 9.05 |
| Build manifest | 159.17 | 134.38 | −15.6% | −23.6 to −14.2% | 16.0% | 9.23 / 9.62 |
| Public web manifest | 63.78 | 77.58 | +21.3% | +20.7 to +22.4% | 3.0% | 9.22 / 9.50 |
| Build and project | 223.26 | 217.86 | +7.3% | −4.2 to +54.2% | 25.3% | 9.50 / 9.81 |

[observed] Each peak is the median of three child process high-water
marks, including fixture compilation. It does not isolate allocation
traffic. K includes the Rust representation boundary. The host was
shared and some pairs had large scheduling delays. The integrated
result is unresolved and web projection regressed. Keep shipping Rust.

[inferred] Profile web conversion and the double traversal for the
digest in the separate integrated optimization pass. Prioritize
measuring an all-K caller that retains the value tree through hashing.
The noise control is already as large as the apparent build improvement.
There is no evidence here for adopting the combined path.

## Integrated comparison

[observed] The stock and adapted Cargo runs both exited 101. The three
agent tests and all 19 exact-agent-mcp tests passed on each side. Both
it processes aborted on a stack overflow before the unsaved cases.
The other Contract targets alone contributed 456 passes, nine failures
and one ignored case per run. The first group check failed because
the two required unsaved cases never ran. The original suite records
remain in evidence.json.

[observed] An isolated run of stack_depth::deep_whens_fit_a_small_stack
in each build reproduced the abort on its explicit 2 MiB stack. The
unmodified binaries listed the same 1,928 cases. The group now runs
each depth test in its own process and the other 1,913 tests together
after this failure. The parser checks every name, including Rust tests
with a “should panic” suffix. A separate Cargo rebuild restored the
unmodified Rust implementations before the second partitioned run.

[observed] The v1 layout can address only one u32 range per loan. The
adapter saturates growth at the final representable length. A single
larger tree would need segmented access to preserve the full Rust input
domain. The proposed transport extension is recorded in NOTES.md.

[observed] Each partitioned run had 1,819 passes, 107 failures, one
ignore and one abort with no differences by name. Each full Contract
total was 2,275 passes, 116 failures, two ignores and one abort. Both
unsaved cases passed. Both Cargo commands still failed. This limits
the three rows to rung 2. The final comparison replayed the recorded
outputs and rejected eight alterations covering lost tests, changed
outcomes, counts, skips, dependencies and driver errors.
