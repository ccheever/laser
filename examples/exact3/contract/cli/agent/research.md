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
approved 581 sites and retained 762 runtime checks. This excludes
repeated dependencies in the library builds. No per-module approval
count fell from the preceding group evidence. The native test driver
reports every named test and all three arms. The ten suites also ran
on Wasm. The oracle reproduced 302 original transcript rows including nine
refused manifests, plus 21 unfilled web tuples from the lead. The four seeded sweeps each ran a million inputs.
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
output node. The final samples rejected 455 of 475 faults with zero
timeouts. See [the ledger](mutation-survivors.tsv) for the other 20.
These are sampled mutations. Unsampled changes remain a risk.

[observed] The compiler required explicit imports of CliToolBatch even
where the local binding inferred its type. Counted loops together in
replay helpers failed Lean cutpoint checks. Explicit while cursors
worked. Wasm's arena layout disallowed a stack override, so the replay
now uses smaller fixture buffers sized against the same vectors. The
first reduced signature loan failed fixture 29. Restoring the original
face buffers fixed it. Production uses dynamic loans throughout.

## Reconciling the shared tool interfaces

[observed] Both sides of the integration merge had already moved the
retry checkpoint and web materialization into K. Nesting the operations
would stage and extract the same append twice. The merged group keeps
one append and one web writer. It checks the tuple's exclusive end
against the staged cursor before publication, finds the typed name
handle and checks digest presence. The typed row expires with its
immutable source. Rust never selects tools from the original manifest.

[observed] All 39 manifest tests and 21 direct tuple tests ran on
each target. The five extra controls skipped the transaction, replaced
its result, changed one published tool, skipped the web call or
replaced its returned tuple. All were caught. The first test helper
passed two named arguments in the wrong order. After correcting it,
every replay entry completed. The manifest's Lean approvals increased
from 60 to 64 with 104 residual sites.

[observed] The edited agent_manifest.lsrk rejected 37 of 40 seeded
mutations. The first comparison with the old ledger reported
audit_agent_manifest. The new sample moved the lookup check and
changed which two comparisons survived. The signature word count
is positive on success and the digest is always 64 bytes. The third
mutation suppresses an unreachable missing-handle branch. The other
11 K files keep their earlier measurements from 02b30ad327. Each
historical digest was checked with the original dependency tree
and the current test, vectors, command and compiler. The routes,
schema and tool_schema samples imported the prior manifest writer.
All three ran the normal replay with the new writer.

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
| First face digest | 4.30 | 3.24 | −25.6% | −26.7 to −24.7% | 1.0% | 9.02 / 9.09 |
| Build manifest | 157.07 | 133.50 | −14.8% | −22.9 to +49.2% | 19.5% | 9.36 / 9.66 |
| Public web manifest | 64.13 | 76.43 | +18.3% | +7.1 to +20.1% | 8.0% | 9.25 / 9.55 |
| Build and project | 250.10 | 218.06 | −6.0% | −24.2 to +11.1% | 41.2% | 9.48 / 9.81 |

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

## Shared-machine check and binding limits

[observed] Neither source function family accepts a floating parameter
or returns a float. JSON numbers enter as values. The updated oracle
checks both signs of zero, both signs of the smallest binary64 subnormal
and the maximum finite value through K's shape conversion. It compares
the returned bits to both the input and the original Rust method.
Rust maps infinities and NaN to null before passing the value to K.
There is no platform min or max operation to emulate.

[observed] An estimate for a canonical digest buffer can exceed u32 even
when the final serialized prefix fits. Both initial estimates now use
saturating arithmetic and clamp at the last representable length. Ten
checks exercise the arithmetic without allocating GiB of data. The
actual typed tree still has u32 offsets. The generated Rust binding for
repro/loan.lsrk rejects a longer slice before entering K. A segmented
protocol would require a shared interface change already noted for
the lead. The limitation concerns inputs outside the v1 representation.

[observed] The new kmutate executable changed the previous cache key
without changing the module under test. The archived samples keep
their original hashes and provenance. The replay key checks the
module-specific transcript, generated K test, staged imports including
joined vendor code, runners and pins. The historical schema, tool_schema
and routes samples still describe the earlier imported manifest. Their
changed_imports fields make this visible. No faults were reseeded.
The two future commands passed on unchanged scalar and arena fixtures.
