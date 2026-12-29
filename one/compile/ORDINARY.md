# Ordinary code edits: the 100 ms target remains open

This is the experiment for [LLP 0068.033](../../llp/0068.033-ordinary-code-edits.research.md).
It changes no compiler default. The compiler was the `.lsrr` tree at `27867a4bf7`,
equivalent to public `bf6ed6fcf3`. The later filename migration was not timed.
The evidence contains actual copied-compiler source and checker digests, timings,
object hashes and status. Application sources, generated C and private diagnostics
remain in owner-only local directories.

The [native-free control](ordinary-floor.evidence.json) still needed about 117–121 ms
for ordinary edits, with p90 values of 126–134 ms. Current native objects were supplied
before timing, then ordinary frontend checks, real relinking and publication ran.
This look-ahead work is diagnostic evidence. It is not an implemented speedup. The
one-function control was worse. Prediction was withdrawn before implementation.

The [first 72-edit run](ordinary-first.descriptive.jsonl) is retained as descriptive
evidence. Its ordinary hashes later matched 72 separate references in the
[supplementary reconciliation](ordinary-reconciliation.evidence.json). That script
reused its output path, and historical resets and optimization fallback observations
were incomplete. The initial ordering and row bootstrap do not establish qualification.

The [corrected repeat](ordinary-repeat.evidence.jsonl) used three families of 24
unique executable changes: arithmetic, predicates and a shared helper. It randomized
balanced orders, used new empty caches and never-existing reference outputs for every
ordinary and smaller-group object, checked resets and every unchanged request, and
compared 18 native inputs per variant in isolated processes. Every variant changed
executable bytes; all 72 clean-byte/native comparisons passed. No optimization
fallback was observed. The [public controls](ordinary-checks.txt) exercise invalid
input, retained bounds/null/overflow checks, recovery, stale publication, overrides,
fallback, inapplicable edits and private diagnostic containment.

The shared Mac's recorded one-minute load ranged from 105.1 to 201.5. Every sample is
retained. The repeat is explicitly descriptive, and it is not a second qualifying run.
The compiler/runtime checks completed; no speed qualification follows.

| Family | Direct checked bytecode median / p90 | Ordinary session median / p90 | Smaller-group session median / p90 |
|---|---:|---:|---:|
| Arithmetic | 1273 / 1869 ms | 1018 / 1455 ms | 878 / 1265 ms |
| Predicate | 989 / 1476 ms | 676 / 1001 ms | 698 / 1003 ms |
| Shared helper | 845 / 1139 ms | 653 / 822 ms | 646 / 815 ms |

All 216 corrected timed requests exceeded 100 ms. The largest was 3155 ms. The raw
metadata includes paired contiguous-block resampling with six-row blocks; its
intervals describe this loaded run and provide no general performance guarantee.
The ordinary session accounts for much of the difference. Smaller groups did not
establish an independent reliable improvement across all three families.

Corrected no-change medians were 430 ms for direct bytecode, 320 ms for the ordinary
session and 347 ms for smaller groups. Session startup cost 654/624 ms. Initial builds
cost 3566/2878/3519 ms respectively. Parent RSS was 36,496/37,616 KiB for the two
sessions, excluding workers and Clang. Cache totals were 1,455,565/1,455,623/986,383
bytes. Source/tool checks, forks, scheduling and protocol outside `laser.main` added
about 109/111 ms at the median under this load. That difference is not an isolated
measurement of identity hashing. Reducing native compilation alone cannot remove it.

The [unchanged-function native comparison](ordinary-native.evidence.json) checked the
same 18 answers after new cold builds, then made 24 paired rounds of 20,000 calls with
an ordinary repeat as a noise control. Median call costs were 12.45 ns ordinary,
12.95 ns repeated ordinary, 13.575 ns smaller groups and 15.4 ns one-function units.
Point changes were +4.0%, +9.0% and +23.7%, where positive means slower. The noise
interval was wide. This one function establishes no whole-engine runtime parity.

Ordinary/smaller/single object sizes were 92,104/93,520/85,296 bytes; executable sizes
were 57,868/57,840/52,460 bytes. Cold-build maximum RSS reported by `/usr/bin/time -l`
was about 97–99 MB; this is not synchronized aggregate memory. Native execution used
15-second functional and 60-second throughput deadlines with core dumps disabled.
The timed edit run itself preceded the later integrated native-deadline and digest-label
hardening; all of its observed specimens terminated.

Keep the measurement tools and earlier smaller-group setting opt-in. Retire the
single-function repeat, preserve its first-run evidence and keep ordinary defaults.
The target and runtime comparison remain open. No consumer adoption, cache proof or
new language feature follows from these results.

## Reproduction

Use the current integrated compiler and an isolated copy of the pinned Ibex
source with the current `.lsr` suffix. The harness applies the syntax adjustments
described in [the earlier trial](../../llp/0068.032.001-ibex-proofs.rfc.md#reproduction).
These commands produce new measurements. The timed historical sample used
the earlier suffix and compiler. A separate [native check](ordinary-native-lsr.evidence.json)
with the current tree matched all 18 inputs and ran 24 rounds for each of the four profiles.


```sh
(cd r/blocks && lake build)
python3 -B one/compile/ordinary_checks.py NEW_PRIVATE_CONTROLS_DIRECTORY
python3 -B one/compile/ordinary_floor.py /path/to/local/ibex/s NEW_PRIVATE_FLOOR_DIRECTORY
python3 -B one/compile/ordinary_edits.py /path/to/local/ibex/s NEW_PRIVATE_OUTPUT_DIRECTORY 1 --omit-single
python3 -B one/compile/ordinary_native.py /path/to/local/ibex/s NEW_PRIVATE_OUTPUT_DIRECTORY/1 NEW_NATIVE_SUMMARY.json
```

Use new output paths. The last command consumes the trial in
`NEW_PRIVATE_OUTPUT_DIRECTORY/1` and restores the original digits source in
that private copy. Keep the original input directory unchanged. The benchmark
copies the compiler files and records their digest, removes ambient compiler,
header and loader overrides and assumes a fixed SDK and toolchain. Builds use
two jobs, native `-O3` and the ordinary checks. A failed experiment retains
private diagnostics and earns no qualification.
