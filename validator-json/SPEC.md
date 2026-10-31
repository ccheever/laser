# Independent JSON tape specification — Draft

[inferred] This package supplies the independent specification requested by
[decision J4](../llp/0002.003.002-json-showcase-record.research.md#3-decisions).
The normative local definitions are [JsonSpec/Spec.lean](JsonSpec/Spec.lean),
namespace `JsonSpec`, and `parse : ByteArray → Option Tape`. The core is 260
lines. This document explains its correspondence to the RFC and the
[showcase contract](../showcase/json/CONTRACT.md).

[observed] Three independent model-family reviews judged the specification
ready to prove against ([review record](../llp/0002.003.002-json-showcase-record.research.md#4-round-1-of-the-prototype-and-the-j4-review)).
This follow-up closes Opus Low 1 and Low 2 with kernel proofs; the core
`JsonSpec/Spec.lean` is byte-for-byte unchanged from the reviewed version
(SHA-256 `1422852fa0e9cd4825a17bf58e45cc82043226c026cbaabf656c404de321c1bf`).
No parser refinement proof is claimed.

## Rules and sources

[inferred] The references below distinguish RFC grammar from the narrower
showcase profile. RFC links name clauses; this lane used no network.

| Rule in the functional specification | Definition | Source |
|---|---|---|
| Exactly one value, with optional leading/trailing JSON whitespace; all input must be consumed | `parse`, `value`, `ws` | [RFC 8259 §2](https://www.rfc-editor.org/rfc/rfc8259#section-2); contract paragraph beginning “Pure unbounded RFC grammar” |
| Whitespace is precisely space, tab, LF, CR | `whitespace`, `skipSpace` | RFC §2, `ws` production |
| The top-level value may be a scalar | `value` | [RFC §3](https://www.rfc-editor.org/rfc/rfc8259#section-3); same contract paragraph |
| Objects have string keys, colons and comma-separated values; arrays have comma-separated values; no trailing comma | `value`, `separated` | [RFC §4](https://www.rfc-editor.org/rfc/rfc8259#section-4), [§5](https://www.rfc-editor.org/rfc/rfc8259#section-5) |
| Preserve every object member and its order, including duplicate and equivalently decoded keys | ordered `Tape`, object branch of `value` | RFC §4 discusses uniqueness/interoperability; contract explicitly retains duplicates in order |
| Literal spellings are exactly `true`, `false`, `null`, in lowercase | `literal`, `value` | RFC §3 |
| Number grammar is `-?(0\|[1-9][0-9]*)(\.[0-9]+)?([eE][+-]?[0-9]+)?` | `number`, `digits` | [RFC §6](https://www.rfc-editor.org/rfc/rfc8259#section-6); contract paragraph beginning “Number syntax” |
| Integer syntax admits only `[-2^63, 2^64-1]`; positive values above `2^63-1` are unsigned | `digitsLE`, `number` | Contract “Number syntax”; RFC §6 permits range limits |
| Dot/exponent syntax admits exact absolute decimal values strictly below `2^1024 - 2^970`; zero and underflow are accepted | `overflowMidpoint`, `decimalFits`, `exponentMagnitude` | Same contract paragraph; RFC §6 permits range/precision limits |
| Only quoted strings; refuse raw bytes below `0x20`; recognize exactly the eight short escapes and `\uXXXX` | `string`, `stringBody`, `simpleEscape`, `hex4` | [RFC §7](https://www.rfc-editor.org/rfc/rfc8259#section-7) |
| Decode a high/low UTF-16 surrogate pair to one scalar; refuse isolated, reversed or mismatched surrogates | `stringBody`, `surrogateScalar`, `encodeScalar` | RFC §7 and [§8.2](https://www.rfc-editor.org/rfc/rfc8259#section-8.2); contract deliberately narrows the RFC ABNF to Unicode scalars |
| Raw input must be valid UTF-8; preserve raw UTF-8 bytes and encode escapes as UTF-8, without Unicode normalization | `parse`, imported `Validator.Utf8.Spec.valid`, `encodeScalar` | [RFC §8.1](https://www.rfc-editor.org/rfc/rfc8259#section-8.1), §7; contract tier (iii) |
| At most 1,024 simultaneously open arrays/objects, including empty containers | `maxDepth`, `value` | Contract paragraph beginning “The shared call boundary”; [RFC §9](https://www.rfc-editor.org/rfc/rfc8259#section-9) permits depth limits |
| Input length is at most 64 MiB = 67,108,864 bytes, counting whitespace | `maxBytes`, first branch of `parse` | Same contract paragraph; RFC §9 permits size limits |
| Refuse an initial BOM, comments, multiple documents, trailing commas and non-JSON whitespace | grammar branches and complete-input check | Contract “Pure unbounded RFC grammar”; RFC §§2–7; RFC §8.1 permits a different BOM policy, which this profile declines |
| Output ordered container events, decoded string bytes (keys included), numeric spans/kinds, booleans and null; no partial tape on refusal | `Event`, `Tape`, `parse`, `project` | Contract tier (iii), “canonical projection”, and “ordered event-tape contract” paragraphs |

## Functional form, totality and independence

[inferred] The functional grammar itself is the specification. `value` chooses
one RFC value production; `separated` supplies the comma/closer grammar for
arrays and objects; `stringBody` implements the alternatives of `char`;
`number` follows the number production. There is no structural-index stage,
SIMD classification, fragment IR, recovery machine or implementation tape
layout. UTF-8 validity reuses the independent Unicode Table 3-7 definition in
[Validator/Utf8/Spec.lean](../validator/Validator/Utf8/Spec.lean), not its
validator implementation or algorithm model.

[observed] All definitions are total Lean functions. Byte scanners recurse on
strict tails. `value` recurses on the remaining permitted container depth.
`separated` retains its reviewed bound `input.size + 1`.
[JsonSpec/Fuel.lean](JsonSpec/Fuel.lean) closes **Opus Low 2**:
`separated_fuel_eq` proves exact equality, including refusals, for any two
fuels at least `c.rest.length + 1`, provided the item reader cannot increase
the remaining length. Even a zero-byte item is safe because recursion must
consume a comma. `value_length` and `member_length` prove that property for
the actual array and object readers. `array_fuel_adequate` and
`object_fuel_adequate` specialize the result to `sourceBytes + 1` for cursors
within the source. Whitespace and all primitive readers also preserve the
length bound. This mechanizes the fuel argument without altering the grammar.

[inferred] `Parses b t` names the graph `parse b = some t`.
`parse_iff` is consequently definitional, **not** an independent relational
adequacy proof. `deterministic` proves uniqueness of that graph's result.
Future implementation theorems must refine these reviewed definitions; none
is established by the differential tests.

[inferred] Numbers are checked without floating-point arithmetic or conversion.
Leading zeroes are removed from the coefficient, decimal order is compared
with the midpoint's decimal width, and equal orders use a zero-padded
lexicographic comparison. The midpoint is computed from `2^1024 - 2^970`,
not copied from an arm's decimal literal. Any digits beyond an equal midpoint
prefix can only increase magnitude, so equality of that prefix is refused.

## Choices requiring profile review

[inferred] These choices resolve wording or representation details; they are
flagged for review rather than silently inherited from an implementation.

1. **Inclusive size limit.** “64 MiB size limit” means `size ≤ 64 * 1024 * 1024`,
   not strict inequality. Whitespace and all source bytes count.
2. **Depth counts containers, including empty ones.** Root arrays/objects count
   as one; scalar roots count as zero; a scalar inside the 1,024th container
   is allowed. This reads “simultaneously open arrays/objects” literally.
   The supplementary comparison exposes an incumbent adapter violation here.
3. **Numeric kind is retained but not serialized in the canonical span stream.**
   `Event.number start stop kind` distinguishes signed, unsigned and decimal
   syntax. The contract's proved projection specifies only tag 6 and two
   offsets, so `project` erases kind and `numberKinds` emits a separate test
   channel using 7/8/9. Dot or exponent always means decimal kind, even for
   mathematically integral values. Integer `-0` is signed. Decimal negative
   zero is preserved by its original source span; conversion is not modeled.
4. **Exact exponent, without saturation.** The contract explains saturation at
   1,000,000,000 as a way to preserve its exact refusal decision under the size
   cap. The specification instead uses an arbitrary-precision exponent,
   removing that implementation device from the trusted rules. Exact value
   and the stated strict threshold determine refusal; no extra exponent cap
   is introduced. This is intentionally inefficient on pathological inputs.
5. **Strings are bytes, without normalization.** Payloads are unescaped UTF-8,
   preserving NUL, noncharacters, and distinctions such as composed versus
   decomposed characters. No extra scalar restrictions are inferred.
6. **A pure byte boundary.** Padding, alignment, arena sizes and allocation
   behavior belong to implementation refinements, not to `ByteArray → Option
   Tape`. The function observes exactly the supplied logical bytes. A refusal
   returns `none`, without an error offset or partial result.

## Tape projection and the comparison adapter

[inferred] [JsonSpec/Projection.lean](JsonSpec/Projection.lean) emits the
contract's span projection: tags 1/2 for array open/close, 3/4 for object
open/close, 5 plus a little-endian u64 length and UTF-8 bytes for strings,
6 plus little-endian u64 start/end byte offsets for numbers, and 10/11/12 for
true/false/null. End offsets are exclusive and exclude following whitespace.
Strings used as keys have exactly the same event as string values. Container
jump links and storage addresses are absent.

[observed] The harness adds `--spec-cases CORPUS_LIST DIRECTORY` and
`--spec-dump CASE_LIST DIRECTORY`. Its existing case generator is shared with
the exporter, preserving the exact mutations and RNG sequence. The dump takes
Rust and Laser numeric events **before** `convert_numbers_outside_claim` and
uses their actual source spans. Their kinds are classified from those spans.
For simdjson, DOM supplies acceptance, ordered events, decoded strings and
numeric kinds; an untimed lexical adapter recovers numeric source positions
in order because DOM discards positions. That scanner skips strings, including
escaped quotes/backslashes, and does not use the Lean or Rust parser.

[inferred] The transport file contains, per input: one accept byte, two
little-endian u64 lengths (projection bytes and kind count), then both byte
streams. Rejection has zero lengths. The Python comparator checks every byte,
all directed expectations, record count and complete source-corpus coverage.
Display hashes are provenance, not the equality oracle. The dump applies the
harness's existing `MAX_BYTES` entry cap before allocating an engine. The
above-cap case checks that caller boundary and the Lean refusal, rather than
calling an arm with an input its workspace constructor forbids.

## Agreement and discrepancies

[observed] [agreement.json](agreement.json) records the complete original
suite: **36,157 inputs**, including **all 1,917 corpus files**, and **144,628**
Lean-to-arm comparisons. Every arm and `JsonSpec` accepts 4,220 and refuses
31,937. The accepted canonical projections total 43,479,108 bytes and contain
1,125,593 numeric events per arm. Acceptance, complete span projections and
numeric kinds agree throughout: **zero disagreements**.

[observed] The supplementary suite is the original suite plus 395 independent
profile edges, including the exact 64 MiB boundary, one byte over, Unicode
boundaries, exact decimal midpoint neighbors, huge exponents, and empty/mixed
container depth boundaries. Its results are in
[agreement-edges.json](agreement-edges.json). Three inputs expose one defect
class in arm (b): 1,025 simultaneously open containers with an empty innermost
array/object. The other arms and the specification refuse them. Each appears
both as an acceptance discrepancy and a violated directed expectation, so the
report contains six discrepancy records. See
[DISAGREEMENTS.md](DISAGREEMENTS.md) for the RFC/contract adjudication and
reproduction. The runner retains a failing exit status for these findings.

[observed] The Low 1/Low 2 follow-up reran `differential.py` and
`differential.py --extra-edges --raw raw/with-edges --output agreement-edges.json`.
Both reports are identical to the reviewed reports in every field except
`spec_source_sha256`, which now also records the two proof modules. This
includes every acceptance/tape/kind aggregate, the input and executable hashes,
and the exact six discrepancy records for the three incumbent depth defects.
The original run exits 0; the supplementary run retains its expected exit 1.

[observed] The original end-to-end differential still passes **36,157 cases /
1,301,652 calls**, with all three tiers, four arms, three padding patterns and
rotating alignment. The two existing Rust regression tests pass. This checks
that sharing the generator and adding dump modes preserves existing behavior;
it does not repair the newly found contract-adapter defect.

## Sanity proofs and trusted base

[observed] [JsonSpec/Sanity.lean](JsonSpec/Sanity.lean) proves trailing-comma
and unknown-escape refusals; leading-zero, multiple-document and whitespace
refusals; surrogate decoding and unmatched-surrogate refusals; escaped NUL;
duplicate retention and byte offsets; unsigned classification; integer and
decimal refusals and underflow; refusal at depth 1,025 with both scalar and
empty innermost arrays; and rejection of every input above the size cap.
The depth proof uses induction on an arbitrary opening-bracket prefix.

[observed] [JsonSpec/Boundaries.lean](JsonSpec/Boundaries.lean) closes
**Opus Low 1** with acceptance on the other side of every named limit.
The statements expose the full expected tape, including number kinds and
source spans. The new theorem inventory is:

| Theorems | Kernel-checked statement |
|---|---|
| `minSigned`, `maxSigned`, `maxUnsigned` | The signed endpoints and unsigned maximum have the expected kinds/spans; existing `unsignedBoundary` covers the first unsigned value |
| `aboveDblMax` | `1.7976931348623158e308` is accepted as decimal, above DBL_MAX and below the overflow midpoint |
| `belowMidpoint`, `atMidpoint` | The midpoint minus 10^-6 is accepted with span `[0,316)`; the exact midpoint with `.0` is refused |
| `parse_of_size_le`, `parse_at_maxBytes` | At every size ≤ the cap, including equality, `parse` equals its UTF-8/document grammar expression; no 64 MiB literal is constructed |
| `array_wrap`, `array_prefix` | General induction wraps a successful inner value in any number of arrays when the remaining depth permits it, preserving its tape and offsets |
| `depth1024`, `emptyDepth1024`, `mixedDepth1024` | Acceptance at exactly 1,024 containers: a scalar inside 1,024 arrays; 1,024 arrays with an empty innermost array; 1,023 arrays around an empty object |
| `utf8_of_ascii`, `parse_eq_some_of_value`, `zero_before_close`, `empty_array_value`, `empty_object_value` | Supporting UTF-8, complete-document and innermost-value facts |
| `separated_fuel_eq`, `array_fuel_adequate`, `object_fuel_adequate` | Fuel independence and the actual container-call specializations described above |
| `skipSpace_length`, `ws_length`, `byte_length`, `literal_length`, `scanDigits_length`, `stringBody_length`, `string_length`, `byte_pair_length`, `digits_length`, `number_length`, `separated_length`, `member_length`, `value_length` | No successful reader increases the remaining source length |

[observed] There is no greatest exact decimal strictly below a real threshold.
`belowMidpoint` chooses the greatest multiple of 10^-6 below the midpoint;
its text is constructed from `overflowMidpoint - 1` followed by `.999999`,
so the statement does not depend on a manually copied 309-digit constant.
`atMidpoint` similarly constructs its text from `overflowMidpoint` itself.

[observed] The package builds with Lean **4.34.1** and the already-built path
dependency `../validator`. `#print axioms` is run for `parse`, `parse_iff`,
determinism, every sanity theorem and all 34 new theorems. Only `propext`,
`Quot.sound` and `Classical.choice` appear; no `sorry` or `native_decide` is
used. The build adding the new modules took **10.9 s**, with **2.25 GB** peak
RSS under the guard. Validator targets were replayed from their warm cache.
The core specification remains 260 lines; the boundary and fuel modules are
each below the 1,500-line source cap. The executable and differential adapter
still use the reviewed `parse` directly.

## Reproduction

[observed] Run the following from `validator-json/`. No network is required.
The local `LASER_BIN` below reuses an existing executable; another built local
`laser` may be substituted. Building the harness extracts the supplied,
hash-verified simdjson archive and writes artifacts only under the harness.

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/build-sc-jsonspec2.log lake build
LASER_BIN=/Users/ccheever/projects/laser-lanes/sc-json0/target/debug/laser CARGO_NET_OFFLINE=true cargo build --manifest-path ../showcase/json/harness/Cargo.toml --release --offline
LASER_BIN=/Users/ccheever/projects/laser-lanes/sc-json0/target/debug/laser CARGO_NET_OFFLINE=true cargo test --manifest-path ../showcase/json/harness/Cargo.toml --release --offline
python3 differential.py
python3 differential.py --extra-edges --raw raw/with-edges --output agreement-edges.json
../showcase/json/harness/target/release/json-harness --differential ../showcase/json/bench/raw/generated/all.txt
```

[observed] The supplementary command exits 1 for the three documented arm-(b)
failures; the other commands above exit 0. The Python runner itself wraps the
Lean executable in the guard with `LAKE_JOBS=1 LEAN_NUM_THREADS=1`. Raw inputs,
transport streams and logs are ignored under `raw/`; the tracked JSON reports
pin input, executable and specification-source hashes. Read-only comparison
of existing streams is `python3 differential.py --compare-only`.

[observed] `npm run check` passes, including the new proof modules. The shared Git
index/object store is read-only in this lane, so the gate uses an alternate
index and an alternate object directory under ignored `raw/`; the real index
is unchanged. From the repository root, the exact setup is:

```sh
mkdir -p validator-json/raw/check-objects
export GIT_INDEX_FILE="$PWD/validator-json/raw/check.index"
export GIT_OBJECT_DIRECTORY="$PWD/validator-json/raw/check-objects"
export GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects
git read-tree HEAD
git add -N -- validator-json
npm run check
```

[observed] The gate passes budgets, all 22 caps regression tests, issue format,
and LLP reference/metadata validation. `git diff --check` also passes. No
commit, network operation, clone, remote command or agent delegation was used.
