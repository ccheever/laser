# Frozen lexer contracts, phase 1

[observed] Statements: `Contracts.lean`, `../LexerCore/Contracts.lean`;
composition statements/plans: `../LexerCore/Composition.lean`. The authoritative
call sites are `showcase/lexer/fragment/ir/F0000`–`F0017Z.lean`; locations below
are the **IR's embedded source sites**, not physical Lean line numbers.
[inferred] (orchestrator) These are contracts to prove, not proved summaries.
`FunctionSummary` requires finite scope-local return, checked guards/annotations,
no malformed outcome (including unassigned reads, wide shifts and descriptor
lengths), safe initialized reads, immutable regions, and the declared `Effect`.
`RootSummary` also executes the final return and establishes `observeChecked`.
No precondition assumes successful execution. The two composition proofs alone
are deferred with the phase-1 permission; C1/C2 supply the helper proofs.

| Function | Lane | Summary |
|---|---|---|
| space | C1 | Exact ASCII space/tab predicate; no accesses or writes. |
| letter | C1 | Exact ASCII letter predicate; no accesses or writes. |
| digit | C1 | Exact ASCII digit predicate; no accesses or writes. |
| word | C1 | Exact letter/digit/underscore predicate; no accesses or writes. |
| hex | C1 | Exact ASCII hex predicate; no accesses or writes. |
| punct | C1 | Exact code in 0..41; a nonzero two-byte code requires nonzero lookahead. No accesses or writes. |
| at | C1 | Any u64 index: source byte below descriptor length n+64, zero otherwise; no writes. |
| threshold_digit | C1 | Any u64 index: frozen numeric pool digit plus 48, default 48; result in 48..57, no writes. |
| trimmed_end | C1 | begin ≤ result ≤ finish ≤ n, including all backwards/multibyte branches; no writes. |
| declaration | C1 | start ≤ limit ≤ n gives exact maximal-alphanumeric keyword test; no writes. |
| frame | C1 | Index inside a disjoint token tail initializes exactly one full record to (depth,0,0,0). Preserves the committed prefix and all other bytes. |
| emit | C1 | Bounded span/line/column and one credit when nref=0 append one initialized token; otherwise no token or count changes. Only ntok may change in the state bundle. |
| ident_end | C2 | start ≤ result ≤ limit ≤ n; a leading word byte strictly advances, with total lookahead; no writes. |
| vendor_end | C2 | Returns start or an advancing identifier end after a seven/eight-byte prefix, all within limit; no writes. |
| number_overflows | C2 | Requires nonempty decimal whole, optional nonempty fraction, e/E, optional sign and nonempty exponent digits. Returns bool, with signed counters/order bounded by slice length, exponent ±655359 and significant ≤ max(length,309); no writes. |
| template_end | C2 | start < limit ≤ n plus limit-start tail slots returns None or end in (start,limit]. Writes only that tail; initialized active frames, depth bounds and cursor ≤ limit+1 discharge internal reads/guards. |
| scan_line | D | Root's nonblank/noncomment start, reset classification fields and remaining-byte credit give bounded cursor/state/refusal output and preserved token credit/prefix. Writes only the possible appended-token/template tail; first-token failure preserves old depth. |
| lex_spans | D | Raw contractual entry gives finite successful checked observation, ntok ≤ 2n+1, nref ≤ 20 and consumed ≤ n (consumed=n before twenty refusals). Writes only bounded token/refusal prefixes and the nine field bytes of Level/saved records. |

[inferred] Structural discharge at **every** helper call: `prepareCall` supplies
the exact frozen locals/results, distinct cells and coherent root identities,
initialized parameters, fresh unassigned temporaries, and fresh future cells.
The decreasing call rank prevents recursion. `Context` forwards region identity,
length < 2^64, permissions, pool agreement, and initialized source/pool bytes;
`Effect` preserves other caller cells, immutable parameters and the fresh heap.
Arguments copied into temporaries precede inout reservation in the frozen IR.

[observed] The 29 direct calls and their required discharge obligations follow.
[inferred] These are obligations for the caller proofs, not additional premises
on the raw root input. Pure space/letter/digit/word/hex applications are eagerly
expanded in the IR after argument evaluation; there are no direct call sites
for these five functions. Their expanded expressions use the same meanings.

| Caller → callee | Embedded site | Caller fact immediately before preparing the call |
|---|---|---|
| ident_end → at | scan:41:58 | i < limit ≤ n, so i+1 ≤ n; Source. No at index bound is required. |
| vendor_end → at | scan:138:29 | Bounded start+prefix (prefix 0,7,8) and Source; prefix-offset arithmetic is bounded by n+8. |
| vendor_end → ident_end | scan:141:13 | Prefix test gives start+prefix < limit; preceding at/letter result is true. ident_end's word-progress post gives strict advance. |
| vendor_end → at | scan:146:33 | j < limit ≤ n; j+1 ≤ n and Source, after the whitespace loop. |
| number_overflows → threshold_digit | number:342:15 | significant ≤ slice length ≤ n; inherited immutable threshold descriptor/pool, arbitrary-index contract. |
| number_overflows → threshold_digit | number:379:10 | Padding-loop guard significant < 309; initialized counters and inherited pool. |
| template_end → frame | scan:60:3 | slots ≥ limit-start ≥ 1; scratch ≥ committed and scratch+slots ≤ capacity. Index scratch is free. |
| template_end → at | scan:75:28 | i < limit ≤ n; i+1 ≤ n; Source, initialized top frame and positive frames. |
| template_end → frame | scan:76:9 | frames ≤ i-start < limit-start; scratch+frames lies in tail; preserve initialized older frames via Effect. |
| template_end → frame | scan:90:9 | Same push inequality for the nested-backtick branch; new depth is zero. |
| scan_line → at | lexer:68:19 | i < end ≤ n; Source gives initialized i+1 lookahead or at's total fallback. |
| scan_line → vendor_end | lexer:74:7 | i < end ≤ n; Source and bounded prefix-offset arithmetic. Result is i or strictly larger. |
| scan_line → ident_end | lexer:83:9 | i < end ≤ n; letter/underscore branch gives wordByte=true, so result > i. |
| scan_line → number_overflows | lexer:110:22 | Initial digit loop, optional dot+digit loop, e/E and optional-sign/digit tests establish NumberSlice; only exponent=true calls. |
| scan_line → template_end | lexer:141:22 | i < end; ScanInvariant gives current.ntok+(end-i) ≤ capacity and disjoint tail at scratch=current.ntok, even after refusal. |
| scan_line → at | lexer:153:76 | Color scan ends at i ≤ end ≤ n; Source, arbitrary-index at. |
| scan_line → at | lexer:153:89 | Same cursor/source, only on preceding short-circuit success; first at call writes nothing. |
| scan_line → punct | lexer:158:14 | Initialized c; next=b[i+1] only if i+1 < end, otherwise zero. Exact code bounds and nonzero lookahead prove the 1/2-byte advance stays ≤ end. |
| scan_line → emit | lexer:185:5 | Completed token has begin < i ≤ end, col=begin-base+1; classification/state are initialized. Consumed-byte credit leaves one slot if nref=0; s.line and col+span ≤ n+1. |
| lex_spans → trimmed_end | lexer:215:15 | Physical scan gives base ≤ physical_end ≤ n; returned end remains in that interval. |
| lex_spans → at | lexer:224:38 | pos < end ≤ n after blank check; Source and bounded pos+1. |
| lex_spans → declaration | lexer:229:38 | Nonblank path gives pos < end ≤ n; declaration has no extra syntax assumption. |
| lex_spans → emit | lexer:239:9 | Declaration recovery sets depth=0; pending-newline credit pays synthetic token when direct-last-token branch is unavailable. Span=(base,base), col=1. |
| lex_spans → emit | lexer:257:9 | Strict indent push consumes leading-byte charge; two credits pay indent token plus its future dedent. Initialized state/prefix, span=(base,base), col=1. |
| lex_spans → emit | lexer:272:13 | Each popped charged level releases its dedent credit; span=(base,base), col=1, suppression after refusal. |
| lex_spans → scan_line | lexer:287:17 | Nonblank/comment exclusion, base ≤ pos < end ≤ n, depth ≤ pos, seen/first/second=0 and bad_col=1. RootBudget after indentation processing gives Credit and at least end-pos slots; source/pool/tokens and prefix are initialized. |
| lex_spans → emit | lexer:315:9 | scan_line success has seen ≥ 1; token-byte charge pays line-end token, span=(end,end), col=end-base+1 ≤ n+1. |
| lex_spans → emit | lexer:323:7 | nref=0, count-1 charged levels reserve the EOF dedents; span=(n,n), col=1 and line ≤ n+1. |
| lex_spans → emit | lexer:325:5 | EOF reserve supplies the final slot after all dedent debts; same span/line bounds. |

[inferred] The root's direct last-token copy at lexer:232–237 is **not a call**:
ntok>0 and TokenPrefix initialize all reads; TokenValid bounds the recovered
column+span below 2^24, proving both shift count 8<32 and shift result range.
Its token slot is paid by the pending-newline debt. The five entry assertions
follow InputContract/descriptors, without output-initialization assumptions.
`IndentStack` charges the sum of strictly increasing positive live indents to
consumed bytes: D(D+1)/2 ≤ n and n ≤ 16777214 imply D+1 ≤ 5793 (proved).
The per-line copy establishes SavedSnapshot; restoration recovers that initialized
charged stack. Refusals initialize 12 bytes each before increment/stop at twenty.
TemplateInvariant has frames ≤ cursor-start, initialized active frames, a zero
root-frame depth and bounded depths, including escape cursor limit+1; its tail excludes committed
tokens. All these strengthen the written loop clauses without changing the IR.
