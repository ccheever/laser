# Layout corpus port study

The binary does not provide a library target. oracle/geometry.rs includes
the original module and runs its own embedded tests again with call recording.
The original comparator supplies the answer, exact comparison count and full
unpublished list. The recorder also supplies absent, empty and seeded cases.
No test input is inferred from an expected answer.

The first slice checks unpublished indices only. All 51 distinct cases from
60 calls matched on three arms. Reversing the expected piece-count guard
failed 19. The Lean build retained 19 of 37 checks. The scan owns the output
cursor and zip limit, and treats an empty inline list differently from a
missing box. Ordered differences, range lookup, page and scrolling work
remain to be integrated.

The timing workload will compare identical ordered frames with two text
rectangles and a scrollport per box. Report raw alternating optimized samples,
checksum, planning and packing costs separately, and peak process memory.

## Geometry

The four Rust geometry tests forwarded their calls, including the repeated
comparison work law. With boundary, seeded and dimension inputs, the recorder
logged 130 calls and 101 distinct vectors. The 102nd K test covers malformed
tapes and construction. All passed. Comparison uses the original four passes,
separates a missing measure from zero, and stops at the first changed edge.
The comparator owns the work counter. A separate zip scan records omissions
after the first mismatch. Native fields LcSpan and LcComparison are imported
from shared.lsrk. Local calls pass these records only within geometry.

Nine pairs in bench.json time 12,000 comparisons after 1,000 warmups.
Both sides see 64 equal boxes already in their own representation. Median
elapsed time was 5.49 ms in Rust and 21.38 ms in K. Both median process
peaks were 2,228,224 bytes, including both input representations. No heap
growth is required in either comparison loop. K includes ABI checks and
tape validation. These timings exclude adapter packing and do not establish
end-to-end cost or parity. Keep shipping Rust.
