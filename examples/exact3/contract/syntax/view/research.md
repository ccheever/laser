# Parser experiment

The first slice uses 224 distinct token-kind suffixes projected from the
public raw parser's extent map across harvested inputs. This tests where a
backward search stops. It cannot establish when to call the search or
whether a side table key is correct. The seeded newline-inclusive predicate
failed all 14 corpus batches. A separate test checks absent predecessors.
The production join includes the nested CsParser and CsToken records.
Their signatures and the two explicit targets still require the fixed join.

On 112,000 matched searches per round the first nine alternating pairs in
oracle/bench.txt gave roughly 1.89 ms K versus 1.34 ms Rust, including the
generated ABI in the K path. Process peak RSS was 2,496 KiB for the combined
driver. Both searches borrow the same token storage with no heap allocation
inside the search. These samples cover neither a shipping parser nor
independent per-language RSS. Keep the reference.

## Literal rows, named parts and states

The first native integration matched all 13,142 harvested sources and 213
additional inputs byte for byte in the raw parser's Debug projection. The
additional cases compare CSTs too. No diagnostic or AST normalization occurs
in the comparator. The equality check includes child order, spans, hidden
names and partial errors. Derived Debug omits expression occurrence numbers
on spans. The separate extent comparison covers just token positions.

The seven modules borrow cursor, tree and member declarations directly.
Child requests still reach the stock expression, physical unit, literal
line and computed attribute parsers outside the assigned modules. K decides
when to request a child, which result kinds are admissible, how to combine
rows and which token a refusal names. Slashdash isolation applies to parser
side tables. The local attribute vector in the original closure can still
receive rows, a detail exercised by disabled literal and computed lines.

## View regions

A separate native comparison with all view methods replaced, plus the
app, group, source-target and member requests, matched the same 13,355
raw answers. The test adapter now caches the packed immutable token
stream in each parser, including independent template parsers. The
adapter lends slices on each continuation and never hands a mutable
parser reference to K. Reentering a K function through a C callback
would require unsupported host calls. The request protocol exposes
the decision and lets sibling groups retain their own production logic.
The initial adapter still constructs the query lowering in Rust.
