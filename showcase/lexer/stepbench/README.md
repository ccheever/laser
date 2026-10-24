# Timing the S1 identifier step

[inferred] (orchestrator brief) This measures LLP 0002.003's registered
[step bar](../../../llp/0002.003-validated-native-backend.rfc.md#112-registered-bars):
skip spaces/tabs, recognize and scan a non-vendor identifier, write one
16-byte span, and return the cursor and wrote flag. It measures a step,
not the whole lexer.

## Build and run

[observed] From the repository root, on macOS Arm64:

```sh
node showcase/lexer/bench/corpus.mjs # only if the corpus is absent
RUSTFLAGS='-C target-cpu=native' cargo build --release --manifest-path showcase/lexer/stepbench/Cargo.toml
showcase/lexer/stepbench/target/release/lexer_stepbench --rounds 21 --set all > stepbench.jsonl
```

[observed] `--input PATH` selects the seed corpus; its default is
`showcase/lexer/bench/raw/dev-accepted.cat`. `--set` accepts `all`,
`realistic`, `short`, or `long`; `--rounds` must be positive (default 21).
`--check-only` runs all validation without timing. All three sets and the
S1 cases are validated even when timing only one set. Diagnostics and UTC
milestones go to stderr; stdout contains JSON lines. `--help` lists options.

[observed] The crate has an empty `[workspace]` table and only three local
path dependencies: arm (b), the shared harness/types, and the reference
lexer. There are zero external crates. Building needs Rust, clang and ar;
running needs the binary, the corpus, and macOS system facilities only.

[observed] For Studio A, copy these two files into the same directory:

```text
showcase/lexer/stepbench/target/release/lexer_stepbench
showcase/lexer/bench/raw/dev-accepted.cat
```

[observed] The single command to run there, from that directory, is:

```sh
./lexer_stepbench --input ./dev-accepted.cat --rounds 31 --set all > studio-a.jsonl 2> studio-a.log
```

[observed] A relocation smoke test passed from a temporary directory with
only these two files and `PATH=/usr/bin:/bin`. `otool -L` reports only
`/usr/lib/libSystem.B.dylib`. No repository files, assembler, Rust, Node,
Python, or generated synthetic input files are needed on Studio A.

## Exact work and boundary

[observed] Sources: [Spec.step](../../../validator/Validator/Showcase/Spec.lean),
[entry ABI](../../../validator/Validator/Lower/Contract.lean), and
[observation](../../../validator/Validator/Showcase/IdentStep.lean).
Inputs are x0 source, x1 cursor, x2 writable record, x3 zero-extended u32
line, x4 line start, and x30 return address. The images return cursor in
x1 and flag in x9. Success writes four little-endian u32 fields:
`start, end, line, ((start - lineStart + 1) << 8) | 1`.
Failure returns the cursor after whitespace, flag zero, and leaves output
untouched. Source has 64 LF padding bytes; native scanning needs no n argument.

[observed] [build.rs](build.rs) assembles the original
[`ident_step.s`](../../../validator/lower/ident_step.s) and
[`ident_step2.s`](../../../validator/lower/ident_step2.s) into the executable.
It separately reads the two Lean `words` constants, using the same literal
selection as `check_image.py`. Before executing either image, startup
compares every linked word with those embedded constants. The original is
84 words; the variant is **159 words including eight literal-pool words**
(151 instructions). The RFC's §11.3 count of 151 excludes that pool.
The independent `check_image.py` also passed for both original assemblies,
including its no-relocations check.

[observed] [arm (b)'s new `ident_step`](../arm-b/src/lib.rs) calls its existing
`scan::spaces`, `scan::ident` and `Output::emit`, with its default features
`prefix-1, paired-lines, fused`. Its ordinary START dispatch table recognizes
the first byte; continuation starts at `start + 1`, exactly as in its lexer.
The whitespace guard, scalar one-byte prefix, NEON loops, hyphen lookahead,
and record store are reused. `scan.rs` is unchanged. Whole-lexer indentation,
line-end discovery and punctuation fusion are outside this step's work.

[inferred] (stepbench lane) The fair adapter is [boundary.s](boundary.s).
Every arm receives one indirect outer call and one direct inner call to
its body, with an identical 18-instruction wrapper: a 96-byte stack frame,
save/restore of x29, x30, x24 and d8–d15 (176 bytes of stack traffic), line
zero-extension, two result-move slots, and return. The proved wrappers move
x1/x9 to the C result registers x0/x1; arm (b)'s slots are self-moves.
The Rust body is `#[inline(never)]`; its interface helper is inlined, as
are arm (b)'s original scanners. Disassembly confirmed one shared batch
loop with an indirect call per site and these wrapper bodies. Move
dependencies differ; neither adapter adds scanning or removes scan work.

[observed] The zero-extension is necessary: the first S1 replay caught
unspecified upper bits of Apple's C-ABI u32 argument entering the private
x3 ABI. `mov w3, w3` now runs in every wrapper. The words are unchanged.
The subsequent replay passes all 30,000 cases for all three arms.

[inferred] (stepbench lane) `boundary-empty` measures the same loop and
wrapper with a body containing two result moves and a return. It always
runs fourth, separately from the three-arm rotation. It is a boundary
**proxy**, including argument loads, result black-boxing, batch-loop work
and those two moves, not an isolated call-instruction latency. Its realistic
median below is 1.887 ns/call. No boundary estimate is subtracted from any
reported time. Every timed call has its own 16-byte output slot, visited
in order and reused by all arms; allocation is outside timing.

## Inputs and checks

[observed] The reference `exact_lexer::tokenize_all` supplies the spans.
There is one realistic call per non-vendor identifier token, in source
order. Its cursor is the start of the immediately preceding maximal run
of spaces/tabs, bounded by the physical line start (including indentation
for the first token). Strings, comments and template contents contribute
no invented identifier sites. This input has 94,546 eligible tokens and
83 excluded vendor identifiers.

[inferred] (stepbench lane) Each synthetic set uses every eligible occurrence
as its seed, retaining occurrence order and frequency. Target lengths cycle
uniformly through 1–4 or 24–64. Seed identifier bytes are repeated/truncated
to that length; if the cut ends on a hyphen, the final byte becomes the
seed's first letter/underscore so the whole string stays an identifier.
Leading whitespace cycles through empty, space, tab, and two spaces plus
tab; LF separates calls. Thus the synthetic sets cover all requested
lengths and every 16-byte tail position, rather than depending on the
corpus's 34 naturally occurring 24–64-byte identifiers. They are generated
in memory before validation/timing; their distribution is deliberately synthetic.

[observed] Each final set contains 94,546 calls:

| Set | Identifier bytes/batch | Spaces/tabs consumed/batch |
|---|---:|---:|
| realistic | 552,041 | 209,801 |
| short | 236,363 | 118,181 |
| long | 4,160,024 | 118,181 |

[observed] Before timing, all **283,638** sites compare each arm's cursor,
flag and all 16 record bytes with a bounded scalar transcription of
Spec.step. That transcription also matches the expected reference records
or constructed synthetic spans. Output guards and source/padding are checked.
[check.rs](src/check.rs) then replays `run_image.c`'s exact deterministic
generator (seed `0x51cafe`, all RNG draws including initial record/guards):
**30,000 cases per arm**, including every byte value, non-identifiers,
all-whitespace, random bytes, long runs, and hyphen/vector boundaries.
The original C runner was also built and run for both images: 30,000/30,000
native/spec cases each, with source/padding and output guards preserved.

## Timing and unofficial Studio B result

[inferred] (stepbench lane) One batch means all sites of one set in order.
Five warmup batches per arm precede calibration. A common power-of-two
batch repetition count is increased until the fastest of the three arms
takes at least 5 ms per sample, capped at 2^20 batches. Each round samples
all three arms, rotating their order by one. Sets run in the fixed order
realistic, short, long. Clock reads, UTC commands, load sampling, JSON
formatting and validation are outside timed regions. The per-site argument
loads, indirect call, body, record store, returned cursor/flag black-boxing,
and batch loop are inside.

[observed] JSONL contains a validation row, a sample row for every arm and
round (including the boundary proxy), and summary rows. `ns_median/min/p90`
are nanoseconds per **one complete batch**. `ns_call_*` divides by calls;
`ns_identifier_byte_*` divides by identifier bytes, including the cost of
whitespace and the call boundary in the numerator. `bytes_consumed` counts
identifier bytes plus skipped spaces/tabs; vector overreads and unrelated
source bytes are excluded. Median averages the central pair for even
round counts; p90 is nearest rank, `ceil(0.9 * rounds)`. Ratios divide the
arms' median batch times. `batch` is the repetition count, not the number
of calls in one batch. The round timestamp and load are captured before
its first arm. Set fingerprints cover true bytes, excluding LF padding;
the `file` field identifies the seed corpus for all sets.

[observed] Final run: 2026-10-24 **22:32:56–22:32:58 UTC**, Studio B,
Darwin 27.0.0 Arm64, 21 rounds, one-minute load 4.48–4.60; other lanes
share this machine. Rust 1.99.1, `-C target-cpu=native`, release thin LTO,
one codegen unit. The common repetition counts were 32/32/16 for
realistic/short/long. These are **unofficial**, pending the quiet Studio A run.
Local ignored evidence is `raw/studio-b-final.jsonl` and `.log`.

[observed] All triples below are **median / min / p90**:

| Set | Arm | ns/call | ns/identifier byte | Median time / arm (b) |
|---|---|---:|---:|---:|
| realistic | proved-1 | 3.402 / 3.392 / 3.419 | 0.5826 / 0.5810 / 0.5855 | 0.816× |
| realistic | proved-2 | 4.171 / 4.141 / 4.236 | 0.7144 / 0.7092 / 0.7255 | 1.001× |
| realistic | armb-step | 4.168 / 4.098 / 4.484 | 0.7138 / 0.7019 / 0.7679 | 1.000× |
| short | proved-1 | 2.857 / 2.844 / 2.882 | 1.1427 / 1.1376 / 1.1529 | 1.133× |
| short | proved-2 | 3.494 / 3.421 / 3.518 | 1.3975 / 1.3683 / 1.4072 | 1.385× |
| short | armb-step | 2.522 / 2.480 / 2.586 | 1.0090 / 0.9919 / 1.0345 | 1.000× |
| long | proved-1 | 8.662 / 8.613 / 8.755 | 0.1969 / 0.1957 / 0.1990 | 1.751× |
| long | proved-2 | 11.609 / 11.544 / 11.689 | 0.2638 / 0.2624 / 0.2657 | 2.346× |
| long | armb-step | 4.948 / 4.893 / 5.037 | 0.1125 / 0.1112 / 0.1145 | 1.000× |
| realistic | boundary-empty | 1.887 / 1.884 / 1.896 | 0.3232 / 0.3226 / 0.3248 | 0.453× |
| short | boundary-empty | 1.891 / 1.886 / 1.910 | 0.7563 / 0.7542 / 0.7642 | 0.750× |
| long | boundary-empty | 1.901 / 1.878 / 1.915 | 0.0432 / 0.0427 / 0.0435 | 0.384× |

[inferred] Proved-1 clears the registered realistic step bar in this local
run (about 18% less time); proved-2 is tied within the observed variation.
Both lose on the synthetic short and long sets. These observations make
no whole-lexer or official Studio A speed claim.

[observed] SHA-256 identities for this recording:

```text
dev-accepted.cat: eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b
lexer_stepbench:  feaba040655bd6ab4950351212612af7badb2f593a90eb0fc996d3e5c57d40fb
final JSONL:     c1bb0eed906e64de05df0f6490eede9f33df4b0bb812d880d19ce67e7cd498ff
```

## Governing context and lane choices

[observed] Orientation: `llp/foundation/` is empty; the root LLP and covering
LLP 0002.003 are Draft/current. The relevant scope is the S1 step plus its
benchmark and arm (b)'s interface. Constraints and rationale come from
LLP 0002.003 [§3.3](../../../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary)
(same records), [§3.4](../../../llp/0002.003-validated-native-backend.rfc.md#34-producers)
(words are the artifact), [§3.5](../../../llp/0002.003-validated-native-backend.rfc.md#35-where-the-speed-comes-from-and-the-bars)
and [§3.6](../../../llp/0002.003-validated-native-backend.rfc.md#36-benchmark-discipline)
(competitive ratios and interleaving), and [§11.1–11.3](../../../llp/0002.003-validated-native-backend.rfc.md#111-s0-boundaries-and-bars)
(S0 registration and S1 evidence). No governing reference was found broken.
No LLP policy change or hand-off is needed; Studio A results remain outstanding.

[inferred] (stepbench lane) Choices not fixed by the brief: static clang
linking instead of JIT mapping; a shared wrapper preserving the union of
private clobbers with equal result slots; exporting an interface-only arm (b)
helper instead of copying its scan code; the one-site/maximal-leading-run
cursor convention; synthetic length/whitespace construction above; one
output slot per site; 21 default rounds, five warmups, shared 5 ms calibration,
nearest-rank p90, and a separate unsubtracted empty-boundary proxy; all-set
validation even for `--set`; and FNV-1a set identities plus recorded SHA-256
file identities. The brief's assignment is [inferred] (orchestrator), not a
new claim of a named human's confirmation. No words, proof, or scanner
algorithm was changed. No commit or index operation was performed.

[observed] Lane milestones (`date -u`): start **22:24:12**, harness builds
**22:28:14**, first complete differential equality **22:28:32**, first
timings **22:28:46** UTC, all 2026-10-24. The initial timing used natural
length-filtered synthetic seeds; it is superseded by the full-length
synthetic recording above. The lane's final hand-off records its end time.

## Review notes

[inferred] Two blind reviews (Grok 4.7, GPT 6.1 Sol), 2026-10-24, found no
significant issue in the comparison. Their low-severity points, as they
bear on the result:

- Arm (b)'s helper does slightly *less* than the same token costs inside
  `lex_core`: it keeps the `Output.last` copy and `ntok` increment out of
  the timed path once optimised, and skips the `.min(end)`, `p == end` and
  `//` checks that the full token loop runs before the identifier path
  (Grok 1, 2). Both favour arm (b), so the proved words' advantage on the
  realistic set is conservative. The bar compares `Spec.step`'s work,
  which has none of those.
- The proved wrappers' register moves carry real data dependencies where
  arm (b)'s are no-ops, a fraction of a nanosecond against the proved code
  (Grok 5).
- Source and padding are compared after all three arms per set rather than
  after each arm, and the output check covers 16 bytes either side of the
  record rather than guard pages (Grok 3, 4). The S1 native check
  (`validator/lower/run_image.c`) and the word theorem's store footprint
  cover what these windows do not.
- Synthetic sets now stop before exceeding the contract's input size, and
  the recorded `rustflags` reads Cargo's `CARGO_ENCODED_RUSTFLAGS` (Sol 1,
  2). The Studio A recording's empty `rustflags` field predates that fix;
  the binary was built with `-C target-cpu=native` as documented above.

## Verification record

[observed] Commands run from the repository root and final results:

| Command | Result |
|---|---|
| `node showcase/lexer/bench/corpus.mjs` | Generated pinned corpus: 620 files, 310 dev / 310 held-out; only dev-accepted was benchmarked. |
| `RUSTFLAGS='-C target-cpu=native' cargo build --release --manifest-path showcase/lexer/stepbench/Cargo.toml` | Pass; final warm build 1.57 s. |
| `python3 validator/lower/check_image.py` | Pass: 84 words, no relocations. |
| `python3 validator/lower/check_image.py --variant` | Pass: 159 words, no relocations. |
| `showcase/lexer/stepbench/target/release/lexer_stepbench --check-only` | Pass; first natural-filtered sets 130,294 sites plus 30,000 S1 cases/arm. Final timed invocations repeat validation on all 283,638 final sites. |
| `showcase/lexer/stepbench/target/release/lexer_stepbench --rounds 21 --set all` | Pass; final recording 265 JSONL rows: 1 validation, 252 samples, 12 summaries. |
| `RUSTFLAGS='-C target-cpu=native' cargo clippy --release --manifest-path showcase/lexer/stepbench/Cargo.toml -- -D warnings` | Pass. |
| `RUSTFLAGS='-C target-cpu=native' cargo test --release --manifest-path showcase/lexer/arm-b/Cargo.toml` | Pass: 7 tests, including dev identity, goldens, guard page, no allocation, randomized/boundary checks. |
| `cargo fmt --manifest-path showcase/lexer/stepbench/Cargo.toml -- --check` | Pass. |
| `cargo fmt --manifest-path showcase/lexer/arm-b/Cargo.toml -- --check` | Pass. |
| `cargo tree --manifest-path showcase/lexer/stepbench/Cargo.toml` | Only the three local dependencies. |
| `otool -tvV showcase/lexer/stepbench/target/release/lexer_stepbench` | Inspected shared indirect-call batch loop, native arm (b) body, wrappers and image code. |
| `otool -L showcase/lexer/stepbench/target/release/lexer_stepbench` | Only libSystem. |
| `git diff --check` | Pass. |
| `npm run check` | Pass: budgets, 22/22 caps tests, issue format, 127 LLP documents, 627 references, zero errors. Caps sees tracked files; rerun after the orchestrator adds the new files. |

[observed] The original C harness checks used these commands (repeated with
`--variant` on `check_image.py` and output binary `s1-proved2`):

```sh
python3 validator/lower/check_image.py --header showcase/lexer/stepbench/raw/sc_lower_image.h
clang -O3 -mcpu=native -I showcase/lexer/stepbench/raw validator/lower/run_image.c -o showcase/lexer/stepbench/raw/s1-proved1
showcase/lexer/stepbench/raw/s1-proved1
```

[observed] Inline Python/subprocess verification also passed: relocated
binary plus corpus with no toolchain on PATH; `--set long --rounds 2`
(13 rows, even-count median checked); rejection of zero rounds, unknown
set and unknown option; and `--help`. The final JSONL checker recomputed
all nine statistics in all 12 summaries, verified arm rotations, ratios,
byte accounting and counts, and matched the three SHA-256 identities above.

[observed] Earlier failures were resolved: the first differential run found
the u32-to-private-ABI extension bug described above; clippy requested
`is_multiple_of(2)` for the median branch; one inline Python report shadowed
the builtin `round` with its round-index variable. The corrected checks
all pass. No Lean proof or instruction word was edited.
