# Scalar entry closure audit

[inferred] This is a manual audit against [FRAGMENT.md §2](../../FRAGMENT.md#2-surface-ordinary-v0-laser-with-a-closed-execution-boundary),
not a substitute for lane B's fragment checker or lane A's semantics.
[observed] The audited entry is `lex_spans` in `lexer.lsr`; its static call
closure has 18 functions, listed below. The executable validation and source
revision/hashes are recorded in `NOTES.md`. No compiler or arm (c) source is
changed. The reference boundary is
[LLP 0002.003 §3.3](../../../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary).

| Function (file) | Constructs used; allowlist reason |
|---|---|
| `lex_spans` (`lexer.lsr`) | `[]u8`, scalar `size`/`u32`/`bool` locals, flat `State`/`LexOut` bundles, borrowed `inout List<Token/Refusal/Level>`, `.len()`, indexing/fields, scalar assignments, checked arithmetic, shifts/bitwise packing, comparisons/short circuit, `assert`, `if` expressions, bounded `while`/half-open `for`, nearest `break`/`continue`, direct calls, scalar-record return. These are the §2 buffer, record, scalar, loop and call entries. Public effects are only `trap`. All memory record writes are individual field stores. |
| `emit` (`lexer.lsr`) | Borrowed token list and `inout State`, scalar arguments, `if`, integer `u32.try_from(...).unwrap()`, field reads/stores, checked increment, shift/or. Conversion Options are scalar tags/payloads. No stores after a refusal. |
| `scan_line` (`lexer.lsr`) | Borrowed input/token buffers and scalar/record inouts, indexed bytes, scalar locals, bounded loops, short-circuit guards, `if` expressions, direct calls, early return/break/continue, scalar `Option<size>` inspection/unwrap. All admitted in §2. It returns a numeric refusal id; it does not construct text/errors. |
| `letter` (`scan.lsr`) | One pure scalar boolean expression over byte comparisons and `&&`/`||`. Inlinable predicate, no mutation. |
| `digit` (`scan.lsr`) | One pure scalar boolean expression over byte comparisons. Inlinable predicate, no mutation. |
| `hex` (`scan.lsr`) | One pure scalar boolean expression, direct `digit` call and byte comparisons. Recursively inlinable predicate. |
| `space` (`scan.lsr`) | One pure scalar boolean expression comparing bytes with space/tab. |
| `word` (`scan.lsr`) | One pure scalar boolean expression calling `letter`/`digit` and comparing underscore. |
| `at` (`scan.lsr`) | Borrowed byte parameter, scalar index, `.len()`, guarded indexing, scalar `if` result/default. This is an ordinary direct buffer helper, not a stored view. |
| `ident_end` (`scan.lsr`) | Borrowed byte parameter, scalar cursor, bounded `while`, guarded loads, pure predicates/direct `at`, checked increment, scalar result. |
| `frame` (`scan.lsr`) | Borrowed token list, scalar arguments, four indexed field stores. The `start` field holds frame brace depth; other fields are initialized as scalars. No record construction/copy API on a buffer. |
| `template_end` (`scan.lsr`) | Borrowed input/token scratch, scalar frame count/cursor/depth, two bounded loops, indexed field loads/stores, direct `frame`/`at`, short-circuit guards, nearest continue and early return, `Some(size)`/`None`. Acyclic explicit stack; no recursion, owned stack or closures. |
| `declaration` (`scan.lsr`) | Borrowed bytes, scalar end cursor, bounded loop, pure letter/digit predicates, guarded indexed comparisons, boolean result. This is an ordinary buffer scanner; unlike the five scalar predicates, it is not proposed for predicate substitution. |
| `vendor_end` (`scan.lsr`) | Borrowed bytes, scalar offsets, short-circuit guarded literal byte comparisons, direct `letter`/`at`/`ident_end`, bounded whitespace loop, scalar return. No prefix strings are constructed. |
| `trimmed_end` (`scan.lsr`) | Borrowed bytes, scalar locals, backward bounded loop, guarded 1/2/3-byte loads/comparisons, checked decrements, continue/break and scalar result. UTF-8 whitespace recognition is numeric. |
| `punct` (`scan.lsr`) | Scalar bytes/u32, comparisons, conditionals/early returns and literal-only `match` with default. No punctuation strings or table allocation. |
| `threshold_digit` (`number.lsr`) | `size` argument/u8 result and numeric literal-only `match`, default ASCII `0` (48). The 309 digits encode T; larger indices zero-extend it. No owned constant evaluated during lexing. |
| `number_overflows` (`number.lsr`) | Borrowed bytes, `i64`/`size`/`bool` locals, bounded loops, indexing, direct threshold calls, arithmetic/comparisons/short circuit, scalar safe `u8 as i64`, scalar returns. A buffer scanner returning a refusal predicate, not a scalar-predicate macro. Exponent accumulation tests the previous accumulator against 65536; it does not saturate or parse floats. |

[observed] The only record declarations used by the closure are flat scalar
`Token` (four u32), `Refusal` (three u32), `LexOut` (three size), `Level`
(size/bool), and local `State` (size/u32). `#[id]` and flat-record
`derive(Eq, Clone, Debug)` are §2 metadata; no trait method is called by the
core. Local construction/copy (`State`, `LexOut`, the `last` token snapshot)
uses the admitted scalar bundle operations. Tokens, refusals, level pushes,
backup/restore, and template frames are all written through explicit fields.
Sources: `lexer.lsr`, `scan.lsr`, `number.lsr`.

## Loop inventory and bounds

[observed] Every one of the 19 `while` loops has an explicit integer rank and
bounding invariant. Their source forms are grouped here without omitting any:

| Function / loop | Rank | Written bounding invariant |
|---|---|---|
| `lex_spans`: physical lines | `n - s.base` | `s.base <= n <= 16777214`, `1 <= count <= 5793` |
| `lex_spans`: LF search | `n - physical_end` | `physical_end <= n <= b.len()` |
| `lex_spans`: leading spaces | `end - pos` | `pos <= end <= b.len()` |
| `lex_spans`: pop levels | `count` | `1 <= count <= saved_count <= 5793` |
| `scan_line`: tokens | `end - i` | `i <= end <= b.len()` |
| `scan_line`: integer digits | `end - i` | `i <= end <= b.len()` |
| `scan_line`: fraction digits | `end - i` | `i <= end <= b.len()` |
| `scan_line`: exponent digits | `end - i` | `i <= end <= b.len()` |
| `scan_line`: quoted string | `end - i` | `i <= end <= b.len()` |
| `scan_line`: hex digits | `end - i` | `i <= end <= b.len()` |
| `ident_end` | `limit - i` | `i <= limit <= b.len()` |
| `template_end`: frames | `limit + 1 - i` | `i <= limit+1 <= b.len()`, `1 <= frames <= limit-start` |
| `template_end`: quoted expression | `limit + 1 - i` | `i <= limit+1 <= b.len()` |
| `declaration` | `limit - end` | `end <= limit <= b.len()` |
| `vendor_end`: following spaces | `limit - j` | `j <= limit <= b.len()` |
| `trimmed_end` | `end - begin` | `begin <= end <= finish <= b.len()` |
| `number_overflows`: mantissa | `end - pos` | `pos <= end <= b.len()` |
| `number_overflows`: exponent | `end - pos` | `pos <= end <= b.len()` |
| `number_overflows`: missing threshold digits | `309 - significant` | `significant <= 309`; enclosing branch establishes it |

[inferred] Escape skipping may reach `limit+1`; that explains the template
ranks rather than subtracting an overshooting cursor from `limit`. These
positions never become emitted spans. Each active back edge consumes bytes,
reduces the stack count, or advances the threshold cursor; returns/breaks
are explicit. The six `for` loops in `lex_spans` use saved half-open scalar
ranges `0..count`, `0..popped` or `1..count`; count and popped are bounded by
5793. Their bodies never change those endpoints. The clauses are runtime
checks, not termination proofs.

## Storage and boundary gaps

[observed] Entry assertions enforce `n <= 16777214`, exactly `n+64` readable
bytes, token capacity at least `2*n+1`, 20 refusal slots, and both scratch
lengths at least 5793. The host adapter supplies exactly 5793 scratch slots,
with root initialized by Laser and only initialized prefixes copied/read.
It checks token/refusal/scratch C layouts and verifies all borrowed
pointer/length/capacity descriptors remain unchanged. Allocation and list-growth
counters bracket every timed core call and abort on a change. Sources:
`lexer.lsr::lex_spans`, `bridge.c.in`.

[inferred] Template scratch begins at frozen `s.ntok`; no output is emitted
while scanning a template. After the first refusal, output stores stay
suppressed while scratch stores and recovery state continue. These are the
§5 storage disciplines; proving the charge bounds and initialized-prefix
properties remains S3 work, not a result of this audit.

[observed] No required off-allowlist construct was found in the 18-function
closure. The explicitly specified source/IR boundary remains: two borrowed
scratch parameters are realized as fixed stack regions in the C adapter;
ordinary Laser has no local fixed-array declaration here. The external entry
has five arguments while the Laser entry has seven. `main.lsr`, `sample`,
all 33 tests, driver/build code, and shared `project` are outside the closure.
They use allocation, owned strings/lists, host code and test equality only
there. The optional SIMD facade/IR folding and automated closure certification
are other lanes' work; this audit claims neither.
