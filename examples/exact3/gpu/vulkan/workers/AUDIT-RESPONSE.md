# Vulkan workers audit response

The audit confirmed five complete source rows and two replayed test
rows at rung 2. The two corpus test rows remain at rung 0. The ledger
now points to the four standalone compiler units in owner/. The six
portable units retain their join order. No work was reassigned.

## G1. Darwin and Python 3.9

The registration harness reads Cargo's JSON artifacts and requires
rustix only for targets that use its CPU sampler. The checker disables
thin LTO for release artifacts linked directly with rustc. Pipeline
vector formatting now checks equal field counts explicitly before using
two-argument zip. It rejects missing and excess fields.

The default check runs oracle/portability.py against a Darwin dependency
list without rustix and tests both malformed field counts. The ordinary
pipeline replay compares all 159 records. The Python files parsed under
the Python 3.9 grammar. This pass ran on Linux x86-64. The host fixtures
do not establish a native macOS run.

## G2. Coverage of host-dependent stages

cache_wide_length now uses the native MAP_ANON value on both 64-bit
Linux and macOS. It compares oversized loans of 64 MiB plus one byte,
2^32 minus one, 2^32, 2^32 plus one and 2^32 plus 72. The checker
requires a named successful test and records its count. The Linux cache
and launch harness passed 13 tests.

The pinned Vulkan library excludes Darwin in its crate-level cfg.
Running a different census backend would give no Vulkan evidence.
The checker prints NOT RUN and records status not_run and passed false
for stock and overlay separately for the crate, corpus, census and
parity stages. The strict integrated gate exits unsuccessfully in this
case. The Darwin fixture checks all eight entries. On Linux the checker
compares test names, results and diagnostics on the two trees. See
[the report](REPORT.md) for the blocking host failures.

## G3. Current compiler and mutation records

[The sweep ledger](oracle/sweeps.json) replaces historical.json. All ten
entries carry the full compiler identity from the run on 3214567e.
The G3 entries use the reviewer's fresh Darwin results at 9103dc16d5
and identify the audit by SHA-256. I verified the unchanged source,
rendered test and linked prefix hashes against the published inputs.
The reruns refused 40/40 thread_join, 40/40 kept, 39/40 cache and 39/40
messages mutations. The four other unedited units retain their verified
worker results and original cache keys. I did not repeat these eight
campaigns locally.

The changed warm and compiler_owner campaigns each refused 40/40 with
two jobs, a fixed first stage and no timeouts. Checks validate the
saved file digests, compiler-bound result and documented survivors.
The two equivalent changes remain in [mutation-survivors.tsv](mutation-survivors.tsv).
The cache vectors cover 71, 72 and 73. Both branches at 72 return zero.
The driver vectors cover negative, zero and positive codes including
both i32 extremes. SUCCESS handles zero before the sign test. The
group's radix provider matches snapshots 006 and 007 byte for byte.

## G4. Product arena

The mutation harness appends test methods without rewriting the owner
or its arena budget. The production begin method and the test for
allocation failure call the same K reservation helper. The latter lends
a separate, bounded local arena and verifies rollback with and without
a prior log row. The first stage uses a native development build and C
probes. The release Rust probe checks survivors.

The growth test publishes 1,025 products before claiming any. It consumes
them in reverse order and rejects each second claim. It runs in the
production session and the owner harness. The harness also checks a
stale claim after storage reuse. A scratch negative control restoring
the old 1,024-byte budget returned zero for ticket 11 and failed this
test. The normal control passed.

## Warm retries

The new regression failed on native O3, ASan/UBSan and Pilot before
the fix. A valid open or explicit warm request now clears the previous
kit failure. Operation 10 reads the compiler's persistent loss. The
Rust capture, adapter and K replay agree on both cold-launch sequences
in [launch-vectors](oracle/launch-vectors). Loss creating the first
shader returns -4 then 0 on retry. Loss in the compiler returns -4
on both attempts.
