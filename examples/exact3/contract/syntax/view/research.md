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
