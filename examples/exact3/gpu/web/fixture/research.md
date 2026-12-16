# Port study

See [the audit response](AUDIT-RESPONSE.md) and the final section for
the current implementation. Earlier measurements and samples below
refer to the snapshots at c40c82a9d and its predecessors.

## Earlier checkpoints

The first differential runs Rust-generated tests on Pilot and both native
builds, then checks each export on Wasm. A single mutation checks the
initial slice. See evidence.json for counts. The oracle builds in scratch
under the original manifest. This first pass has no integrated evidence
or timing claim. The Wasm linker needed a local versioned name.

The generator uses the unchanged GPU device schema, wire tree, JavaScript
writer and lifecycle formatting helpers from this checkout, plus base 002
hex. The word arena holds one vector of 82 replies with its checksum.
Seven cases pass on all targets. The pinned schema and corpus match,
and both truncated files differ. The host still needs to write them.

Frame construction uses a 1 KiB command staging array and assigns ranges
in the output itself. All 20 cases passed across three arms and Wasm,
including every recorded byte across the full surface work and variants.
Nine mutations were caught. Lean approved 431 sites with 290 checks left.
The Rust shape conversion uses device decode. Both integrated tests and
104 dependent tests passed with two ignored. Only local headless execution
was exercised. The first K version used release slot arithmetic. A debug Rust overflow
on an invalid slot and uploads exceeding the u32 slice limit are outside
the comparison. The WGPU tests use a CPU-capable host, without proof of
hardware coverage.

The initial eight alternating 2,500-scene pairs included output
allocation and equality on both sides. K writes the encoded frame directly,
Rust builds and encodes it. K lost all eight pairs. Joint peak RSS was
2,296 KiB. The shift halfway through the run and the unmeasured adapter
decode cost preclude a shipping speed claim. The largest authoring cost
was spelling positional wire fields and named arguments together.

## Pre-audit rerun

The device dependency is pinned to the unchanged files at 471fed02.
The later coordinator merge added a stack guard to the device JavaScript
writer. This snapshot uses the original device files with the fixed
schema. The runner compares both generated files with their Rust versions.
Both K coordinates use typed f64 constants before conversion to f32.

An exported checkout passed 20 Rust comparisons plus three boundary
cases on each arm and Wasm. Lean approved 431 checks with 292 residual.
The original nine seeds failed. Both fixture tests and 104 WGPU tests
passed, with two WGPU tests ignored. The additional adapter client runs
every acceptance variant and checks the panic paths. A create-buffer
mutation formerly survived because its unused upload count was always
zero. The new nonzero case rejects it. A u64 capacity calculation and
two boundary tests replace the old doubling guard. See
[mutation equivalents](mutation-survivors.tsv) for the unused storage
and redundant web validation changes. The first pass and the later
resampling of replies used 40 seeds per file. The current
sample counts 77 initial refusals, one rejection
after adding the upload case and two equivalent changes at lines 23
and 28. The two other storage-size explanations at lines 20 and 21
belong to the earlier sample. That slot guard matched debug
Rust on overflow. It did not replicate optimized wrapping there.

## Pre-audit benchmark

Eight pairs of 2,500 scene encodings per side
gave a Rust median of 54.97 ms (35.13–66.67) and a K median of
57.10 ms (35.80–65.29). K won 2 pairs. The paired child process
peaked at 25,060 KiB RSS according to wait4. This number can include
the process launch footprint. It cannot distinguish implementations.
Other jobs were running on this machine. These samples replace the
earlier timing file and do not establish integrated performance parity.

## Independent audit follow-up

The [archived run](evidence.json) passed 24 cases on the three test
arms and Wasm. Lean approved 432 sites with 292 checks remaining.
All 15 fixed mutations failed. The 12 client checks, two generated
files, three recordings and two crate tests passed. Both profiles
matched the Rust panic text and every encoded frame in the new
11-case comparison. The WGPU suite passed 104 tests and ignored two
on this machine. The audit host lacked an adapter and a physical GPU
has not been verified, so the frame row stays at rung 2.

The [new sample](oracle/kmutate.tsv) rejected 77 of 80 changes.
The three equivalent mutations are documented in the
[audit response](AUDIT-RESPONSE.md) and mutation-survivors.tsv,
which retains the earlier storage explanations too.

Eight [pairs of 2,500 encodings](oracle/bench.csv) gave medians of
57.43 ms for Rust and 71.20 ms for K. K won two pairs. Joint peak
RSS was 25,384 KiB, which includes launch overhead.

## Third audit round (compiler 3214567e)

The [run](evidence.json) passed 25 cases (20 generated, 5 private) on
the three test arms and Wasm. Lean approved 434 sites and kept 292
checks (433 and 293 on 91ed8193). All 16 fixed mutations failed, including the one-byte-short
destination the audit found unpinned. Both profiles matched Rust in
11 cases each. 12 client checks, two byte-identical files and two
crate tests passed. WGPU passed 104 and ignored two on this host, so
the frame row is now rung 3. The check also replaces each of four K
calls with a fixed answer and requires the client to fail each time.

The [seed-17 sample](oracle/kmutate.tsv) seeded 219 changes (150 in
frame.lsrk, all 69 in replies.lsrk). 12 survived. Each one has a
reason in mutation-survivors.tsv. Two were checked by hand and
mutate failure returns that the fixed corpus never reaches.

Eight [pairs of 2,500 encodings](oracle/bench.csv) on 3214567e gave
medians of 18.43 ms for Rust (17.25 to 19.84) and 20.03 ms for K
(18.90 to 21.19). K lost all 8 pairs and the median ratio is 1.08.
On 91ed8193 K had won 3 of 8 with a ratio of 1.07. I read the earlier
crossing pairs as noise (an inference). Rust stays ahead by about 8 percent on
this workload. Peak RSS of the paired child was 26,412 KiB including
launch overhead.
