# Independent strict LZ4 block specification — Draft

[observed] Author and implementer: Codex, lane sc-lz4spec; date: 2026-10-31.

[inferred] The normative definition is
[`Lz4Spec.decode : ByteArray → Nat → Option ByteArray`](Lz4Spec/Spec.lean),
with arguments compressed bytes and output capacity. It specifies independent
blocks without a dictionary, with exactly the strict profile in
[`showcase/decomp/CONTRACT.md`](../showcase/decomp/CONTRACT.md#entry-and-exact-refusal-rules).
Success returns every decoded byte; refusal returns `none` without a partial
output or error position. The core is **92 lines**, including comments and
structures. This package is ready for independent review; it contains no
implementation refinement or word proof and claims no completed external review.

[observed] Orientation read the root LLP, empty foundation overlay, current
overlay, [LLP 0002.003 §3](../llp/0002.003-validated-native-backend.rfc.md#3-the-showcase-design),
its shared-boundary and measurement provisions (§3.3/§3.6), and
[JSON decision J4](../llp/0002.003.002-json-showcase-record.research.md#3-decisions).
The package follows the layout and executable comparison precedent in
[`validator-json/SPEC.md`](../validator-json/SPEC.md). No LLP, rule, tracker,
implementation decoder, or assembly image was changed. The only harness
change is an untimed case/result export mode.

## Rule correspondence

[observed] The format source is the supplied, local LZ4 **1.10.0** archive's
[`doc/lz4_Block_format.md`](../showcase/decomp/bench/raw/supplied/lz4-1.10.0/doc/lz4_Block_format.md),
last revised 2022-07-31. Its SHA-256 and the contract's SHA-256 are recorded in
[`agreement.json`](agreement.json). No network source was consulted.

[inferred] The table maps each normative rule to a format clause and the
contract's numbered parser rules. “Format” means that supplied document.

| Rule | Definition | Source |
|---|---|---|
| An independent block starts with a token and a sequence of literals plus an optional match | `Sequence`, `sequence`, `sequences` | Format, “Compressed block format,” opening paragraphs; contract rules 1, 3–5 |
| Literal count is the high nibble; match count is the low nibble plus four | `sequence`, `readLength` | Format, token/literal and `matchlength` paragraphs; contract rules 1, 4 |
| Nibble 15 requires extension bytes; each 255 continues; a byte below 255 terminates, including zero | `readLength`, `extension` | Format, literal Example 3 and match-length extension paragraphs; contract rules 1, 4 |
| Missing tokens/terminators, short literal runs and incomplete offsets refuse | `extension`, `sequence` | Format, length/offset productions and “Safe decoding”; contract rules 1, 2, 5 |
| Offsets are two-byte little endian, in the representable range 0–65535 | `sequence` | Format, `offset` paragraphs; contract rule 4 |
| Offset zero refuses, as does an offset larger than decoded history | `sequences` | Format, invalid-offset paragraph and “Safe decoding”; contract rule 4 |
| Every match has length at least four | `readLength` with base 4 | Format, `minmatch` paragraph; contract rule 4 |
| New match bytes can themselves supply later match bytes | `matchBytes` | Format, “Safe decoding,” overlap-match paragraph; contract rule 5 |
| Final sequence consists only of literals and consumes all compressed bytes | final branch of `sequence` and `sequences` | Format, “End of block conditions” 1; contract rules 3, 5 |
| After any match, final literals number at least five | `ending` | Format, “End of block conditions” 2; contract rule 3 |
| The last match's first decoded byte is at least twelve bytes before the actual decoded end | `ending`, stored decoded match-start position | Format, “End of block conditions” 3; contract rule 3 |
| All-literal blocks may decode to fewer than five bytes, including zero | `ending none` | Format, “End of block conditions” 2, special case; contract rule 3 |
| Empty compressed input refuses; at zero capacity only the one-byte `00` block succeeds | `decode` | Contract rules 1, 3; format represents an empty payload using a token |
| Final token's low nibble is ignored except for the canonical-zero-capacity rule | final branch of `sequence`, `decode` | Contract rule 3; final sequence has no match production |
| Input length and capacity are each at most 2^30, inclusively; output length is at most capacity | `maxBytes`, `decode`, prefix checks in `sequences` | Contract, “Entry and exact refusal rules,” entry paragraph and rules 1–4 |
| Lengths cannot wrap; runs exceeding source or output bounds refuse | exact `Nat` lengths, `readLength`, `sequence`, `sequences`, final capacity filter | Format, “Large lengths” / “Safe decoding”; contract rule 2 |
| Only logical source bytes and returned output bytes are observable | pure `ByteArray` interface | Contract, success/refusal observations and “Padding, slack and wild copies” |

## Functional grammar and independence

[inferred] The functional form alone is the specification. A second relation
would duplicate the grammar without supplying a different source of truth;
none is introduced. Future implementation proofs must establish equality to
this `decode`, including refusals and output bytes. `deterministic` proves
uniqueness of a successful result of this function; it is not presented as
an adequacy theorem for an independently defined relation.

[observed] `sequence` reads one format production into a `Sequence` record.
`sequences` composes these productions with a decoded history and the last
match's decoded start position. `extension` and `sequences` use well-founded
recursion on `input.size - pos`; the kernel checks the decreases. There is no
fuel parameter. `sequence_progress` proves that every successfully read
sequence has `pos < next ≤ input.size`, so the explicit recursion guard adds
no extra refusal. `extension_bounds` and `readLength_bounds` prove monotonic
cursor/length bounds. Extension lengths are bounded before generating data.

[inferred] `Nat` makes lengths exact mathematical integers. The profile's
2^30 bounds and capacity checks replace machine-word overflow behavior: no
wrapped length can succeed. Prefix capacity checks avoid generating an
oversized result; the final filter states the returned-length condition
explicitly. This choice does not model partial writes or the order in which
an implementation reports multiple simultaneous faults.

[observed] Match content is defined by one uniform periodic formula. For a
history of length `o`, valid offset `d`, and match index `j`, it selects
`history[o - d + j % d]`. There are no copy loops, special offset cases,
wild copies, shortcut paths, fragment IR, or reference-decoder calls in the
specification. Only the block-format grammar and the supplied contract
supply decisions. Implementation code is used by the executable comparison.

[observed] [`match_recurrence`](Lz4Spec/Properties.lean) proves, for every
`0 < d ≤ history.size` and `j < length`, with
`out = history ++ matchBytes history d length`, that
`out[history.size + j] = out[history.size + j - d]`.
Its first case reads old history; its second reads a previous match byte.
Thus the periodic formula has precisely the increasing-byte semantics,
including offset one and offset smaller than match length.

## Choices flagged for profile review

[inferred] These choices state the interpretation explicitly. Most are
already resolved by the numbered contract, but the format prose alone is
less precise.

1. **Decoded distances.** The format calls the last five bytes “input” and
   refers to the “end of block.” Here the five bytes are literal payload
   bytes in the final sequence, and twelve is measured in decoded positions,
   from the first byte produced by the last match to the actual decoded end.
   The contract explicitly selects actual decoded end rather than capacity.
   `lastMatchDistanceEleven` uses spare capacity to distinguish those readings.
   The format's consequence that independent blocks below thirteen bytes
   cannot contain a match concerns decoded size; a valid thirteen-byte output
   can have a ten-byte compressed representation.
2. **Strict ending checks are mandatory.** The format says a decoder is
   allowed to reject violations of its ending conditions. This profile
   requires refusal, as the contract specifies. Raw-reference acceptance
   does not weaken it.
3. **All-literal exception.** Five final literals and the last-match distance
   apply only when a match occurred. All-literal blocks of every permitted
   length are accepted. Empty payload has a token; zero compressed bytes
   are not its representation.
4. **Zero capacity is a special canonical case.** At positive capacity,
   tokens `00` through `0f` can represent the empty payload because the low
   nibble of a final token is ignored. At capacity zero, only `00` succeeds.
   The contract explicitly imposes this reference-compatible special case.
5. **Inclusive resource bounds.** “At most 2^30” means equality is permitted
   for both compressed length and capacity. No extra sequence-count, output,
   extension-count, or dictionary allowance is inferred.
6. **No machine or frame state.** The byte function assumes no dictionary,
   preceding call, frame header, checksum, padding, alignment, initialized
   destination, or slack. Descriptor validity, disjoint physical regions,
   preserved memory and the ABI belong to a later implementation theorem.

## Kernel proofs

[observed] [`Lz4Spec/Sanity.lean`](Lz4Spec/Sanity.lean) proves concrete
acceptance and refusal equalities. Acceptance statements give the complete
output bytes, rather than just existence or length.

| Boundary or behavior | Kernel-checked theorem(s) |
|---|---|
| Zero offset; history one byte too short; exact history allowed | `offsetZero`, `offsetPastHistory`, `offsetAtHistory`, `offsetOneBlock` |
| Offset 1, length 8; overlapping period 3 | `offsetOneLengthEight`, `offsetOneBlock`, `offsetThreeOverlap` |
| Four final literals refuse independently of the twelve-byte rule; five succeed | `fourFinalLiterals`, `fiveFinalLiterals` |
| Last-match distance 11 refuses even with spare capacity; 12 succeeds | `lastMatchDistanceEleven`, `lastMatchDistanceTwelve` |
| Minimum match length 4 succeeds | `minimumMatchLength` |
| Nibble 14 needs no extension; nibble 15 requires a terminator, including zero | `literalNibbleFourteen`, `literalExtensionZero`, `literalMissingExtensionZero`, `matchNibbleFourteen`, `matchExtensionZero`, `matchMissingExtensionZero` |
| 255 continuation; truncated literal/match extensions | `literalContinuation`, `truncatedLiteralExtension`, `unterminatedContinuation`, `truncatedMatchExtension` |
| Ending in a match, short offset/literal data, trailing input refuse | `endingInMatch`, `incompleteOffset`, `literalPastInput`, `trailingInput` |
| Exact capacity succeeds; one less refuses, for literal and match output | `exactCapacity`, `capacityOneShort`, `offsetOneBlock`, `matchCapacityOneShort` |
| Empty source refuses; `00` and zero capacity; noncanonical empty tokens | `emptyCompressed`, `emptyCompressedZeroCap`, `canonicalEmpty`, `zeroCapacity`, `nonemptyZeroCapacity`, `finalLowNibbleIgnored`, `noncanonicalZeroCapacity` |
| All-literal exception below five bytes | `shortAllLiteral`, `fourAllLiteral` |
| Capacity 2^30−1 and 2^30 succeed; 2^30+1 refuses | `capacityJustInsideLimit`, `capacityAtLimit`, `capacityAboveLimit`, general `capAboveLimit` |
| Compressed length 2^30−1 and 2^30 succeed; 2^30+1 refuses | `inputJustInsideLimit`, `inputAtLimit`, `inputJustOutsideLimit`, general `inputAboveLimit` |
| Decoded length exactly 2^30 succeeds at equal capacity and refuses at one less | `decodedAtLimit`, `decodedLimitCapacityOneShort` |
| Both raw-reference witnesses in REPORT.md refuse | `rawReferenceZeroWitness`, `rawReferenceEndWitness` |
| Little-endian offset high byte affects refusal | `offsetHighByteMatters` |
| Unique result and all resource bounds on success | `deterministic`, `capacityBound`, `successfulInputBound`, `successfulCapBound` |

[observed] [`Lz4Spec/Boundaries.lean`](Lz4Spec/Boundaries.lean) proves actual
accepted blocks at the compressed-size endpoints without materializing large
arrays. `literalBlock k r` encodes `15 + 255*k + r` literals using `k`
continuation bytes and one terminator. `literalBlock_decode` proves its full
output for every `r < 255` within the profile. At `k = 4,194,303`, terminators
238, 239 and 240 yield compressed sizes `2^30−1`, `2^30` and `2^30+1`.
The accepted exact-limit output is 1,069,547,519 copies of byte 120.
This is success at the limit, not merely a proof that an entry guard permits it.

[observed] [`Lz4Spec/MaxOutput.lean`](Lz4Spec/MaxOutput.lean) also proves
an accepted block with **exactly 2^30 decoded bytes** at capacity 2^30, and
refusal of that same block at capacity 2^30−1. Its compressed size is only
4,210,763 bytes: one literal, an offset-one match of length 1,073,741,818,
then five final literals. The output is specified by `longMatchOutput` and
stays symbolic during kernel checking. This checks the decoded-capacity
endpoint with a full-size output as well as the separate entry-cap examples.

[observed] [`Lz4Spec/Axioms.lean`](Lz4Spec/Axioms.lean) prints the axioms of
all 95 explicitly declared definitions and theorems. The only axioms reported are
`propext`, `Quot.sound`, and `Classical.choice`. There are no admitted proofs,
custom axioms, `native_decide`, or `bv_decide`. Concrete examples use
`decide +kernel`; symbolic endpoint proofs use induction and arithmetic.
Lean is pinned to **leanprover/lean4:v4.34.1**, with no package dependencies.

## Executable comparison

[observed] [`Main.lean`](Main.lean) compiles the exact `decode` using
`lean_exe`. [`differential.py`](differential.py) invokes the harness's new
`--spec-dump LIST DIRECTORY`, then the Lean executable under the required
guard. The dump shares the existing differential generator, including its
case order. It writes each logical input/capacity pair once and invokes
`a-rust`, `d-words`, and the optional diagnostic `b-safe` independently.
No arm's answer supplies the specification's answer.

[inferred] Transport is deliberately simple: a little-endian u64 case count,
then per case u64 capacity, u64 compressed length and those exact bytes.
Each result stream contains an acceptance byte, a little-endian u64 decoded
length and the complete decoded bytes; refusal has length zero. Labels are
in a parallel text file. The comparator checks record counts, EOF, capacities,
acceptance, every decoded byte, and generated-corpus coverage/order. For every
original generated block it also compares Lean output directly with the
corresponding original corpus span. SHA-256 pins are provenance; equality
uses the bytes themselves.

[observed] [`agreement.json`](agreement.json) records **536,394 cases** and
**1,072,788 comparisons** with the two required strict arms. All three accept
355,698 cases and refuse 180,696, producing 895,193,754 decoded bytes per arm
across accepted cases. There are **zero strict disagreements**. All **6,502**
blocks from the **48** packs in `generated/all.txt` are covered, with
**847,754,320** original decoded bytes checked directly.

| Logical case category | Count |
|---|---:|
| [observed] Generated valid blocks | 6,502 |
| [observed] Every generated block at capacity one short | 6,502 |
| [observed] Repeated boundary-block capacity checks / corpus truncations | 72 / 360 |
| [observed] Small seeds, exact and 64-byte-extra capacities | 98 / 98 |
| [observed] Every small-seed truncation | 1,965 |
| [observed] Every alternative byte at each small-seed position | 501,075 |
| [observed] Oversized literal/match length streams, including encoded lengths above 2^32 | 5 / 5 |
| [observed] All offset 1–64 / match length 4–80 pairs, at four capacities | 19,712 |

[observed] Raw `b-safe` accepts **9,841** additional logical cases: **9,731**
with a zero offset and **110** with invalid ending conditions. Every one is
recorded, with zero-based case index, capacity, source bytes, class and raw
output, in [`agreement-raw-disagreements.jsonl`](agreement-raw-disagreements.jsonl).
This is the complete discrepancy inventory, not a sampled set of examples.
There are no cases where a strict success differs from raw output or where
raw refuses a strict success.

[inferred] Resolution follows the sources: offset zero is explicitly invalid
in the format's offset paragraph and contract rule 4; strict ending checks
are required by contract rule 3 and correspond to the format's ending
conditions. Every recorded discrepancy is a raw API permissiveness gap;
the specification and both strict implementations refuse. No answer was
changed to follow a majority. The classifier in Python only labels already
observed raw gaps; it does not supply acceptance or output decisions.

[observed] The required raw witnesses are also kernel-checked independently:
`14 00 00 00 50 61 62 63 64 65`, capacity 14, refuses for zero offset;
`10 00 01 00 50 61 62 63 64 65`, capacity 74, refuses because its last match
starts only nine decoded bytes before the end. Raw acceptance of either
does not satisfy this profile.

[observed] The full harness regression also passes after the export-mode
change: **536,394 cases, 51,493,824 bounded arm calls and 238,584 guard-page
calls**, with zero unexpected disagreements. Its exact result is retained in
[`harness-agreement.json`](harness-agreement.json). It includes all six bounded
arms, all sixteen padding/output patterns and rotating alignment. Raw-reference
gaps remain 155,696 offset-zero calls and 1,760 ending-condition calls.

[inferred] Logical specification comparison does not test padding/alignment
or machine memory safety. The full harness differential separately
checks its 16 pattern combinations and guard-page calls. The new exporter
skips repeated physical-layout calls while retaining every logical case.
No general implementation correctness follows from any finite differential.

## Reproduction and validation

[observed] Run the following from `validator-lz4/`, offline, using the already
available local Rust/Laser toolchain and supplied archives. The Python runner
sets `LAKE_JOBS=1 LEAN_NUM_THREADS=1` and wraps its Lean executable in the same
guard as the build.

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/build-final.log lake build
RUSTFLAGS='-C target-cpu=native' CARGO_NET_OFFLINE=true cargo build --manifest-path ../showcase/decomp/harness/Cargo.toml --release --offline
RUSTFLAGS='-C target-cpu=native' CARGO_NET_OFFLINE=true cargo test --manifest-path ../showcase/decomp/harness/Cargo.toml --release --offline
python3 differential.py
python3 differential.py --compare-only
../showcase/decomp/harness/target/release/decomp-harness --differential ../showcase/decomp/bench/raw/generated/all.txt
```

[observed] Build, seven harness tests, the complete Lean comparison and the original
full harness differential pass.
Raw inputs, result streams, guard logs, and private check-index files stay
ignored in `raw/`; tracked results include all source/executable/input hashes
and the complete raw discrepancy list. The core has 92 lines; every source
file is below 1,500 lines.

[observed] From the repository root, the lane also ran:

```sh
PATH="$PWD/validator-lz4/raw/check-bin:$PATH" npm run check
```

[observed] This passes budgets, 22/22 caps tests, issue formatting, and LLP
reference/metadata validation (zero errors or unchecked references). The
restricted worktree's real index is read-only. The root-scoped Git adapter
under ignored `raw/check-bin/` selects a private index and object directory
under `validator-lz4/raw/`, initialized with `git read-tree HEAD` and
`git add -N -- validator-lz4 showcase/decomp/harness`. Fixture repositories
retain their own indexes. The real index's before/after SHA-256 is unchanged.
After the orchestrator tracks these files in a writable checkout, plain
`npm run check` is sufficient. `git diff --check` also passes.

[inferred] Independent model-family review and any implementation/word proof
remain the orchestrator's next steps. This lane uses no agents, network,
remote commands, clones, stash, or commits.
