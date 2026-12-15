# SVG parsing experiments

The first vectors replay the seven inline sniff inputs plus malformed,
seeded and 4096-byte boundary cases. The early direct eq_at version failed
46 of 53 tests, including empty input. A guarded prefix comparison fixes
the trap. Snapshot 002 supplies base_scalar, base_validate and base_find.
The planned baseline compares alternating batches of the same XML header
probe on optimized Rust and K and reports process RSS including the driver.

## XML and sizing

The open stack is threaded through the start events. Raw names remain in
the validated source. Attribute and body text use a second contiguous
UTF-8 buffer since references cannot expand. Reusing the output as the
stack makes a failed call cheap to discard. The first implementation of
the loop over six-word rows failed Lean on the quotient bound. A local
count works. Fixed-width shared records alone cannot remove the join,
since num returns records and Wasm requires one module.

The 53 XML vectors compare every event, line, field, error and both flags.
The 32 sizing vectors check presence and float bits. Six large style
fixtures and the uncapped seed run via the unmodified Rust tests. A small
private budget exercises overrun and retry under Pilot. The K exact-num
files are unchanged. The native adapter borrows XML only for the call and
allocates Rust Strings when exposing the result. It doubles the rows and
retries on insufficient capacity.

## Stylesheets

Twenty-four sheet queries add raw matching order, dropped selectors,
winners, remaining work and remaining applied bytes. All 163 K checks
across the port passed under laser test and Node, and 14 mutations
failed. Private budget fixtures run via the original Cargo tests.
The first Wasm replay failed Lean at svg_css_case. Splitting inspection
of drops, hits and picks into separate functions resolved the failure.
The CSS code uses snapshot 002 table and order for interning, winner
positions and the stable specificity sort. The committed alphanumeric
transition table comes from enumerating Rust char::is_alphanumeric.
Shared blocks are ranges in a flat declaration vector. Selection scans
all rules instead of indexing candidates by bucket. Class membership
is linear. This can cost more on large unmatched sheets. On work
exhaustion during candidate selection a different visitation order may
leave different unused credit. The public error remains the same.

## Presentation values

The strings, comments, escapes, comma parsing and identifier subset used
by values.rs run in K. The generic name mapping is a local stand-in for
kernel/style/theme/typeface. The 31 font vectors include escaped numbers,
unterminated quotes, generic names and malformed lists. The 37 presentation
vectors include relative-weight boundaries and numeric formatting. All 231
K checks passed on all three arms and Wasm, with 19 rejected mutations.
There is no general CSS token stream API or proof of equivalence for
arbitrary mixtures of escapes and non-ASCII input. The public integration
suite exercises a small fraction of the family grammar.

## Index and full document comparison

Replaced the linear prototype with an index over distinct selector keys.
The matcher visits tag, id and each unique class in input order. Hits
sort on specificity and original position. A reversed insertion order
preserves the candidate order of each bucket. Twenty-two Rust traces
capture the unused credit on either side of work refusal. Varying the
credit mattered. When a mutant stopped after tag candidates, credit 1
gave the same refusal and credit 2 exposed the bug.

The first native dump comparison failed at byte 107889, line 19. Updating
an existing name changed its slot position, losing an unrelated id on a
third assignment. Query before inserting into base_map_bytes and update
only the pointed-to value. The private merge regression mutates that lookup.
When adding fixtures moved four mutation targets, their designated tests
no longer rejected the mutations. They now follow the XML input itself.
The corrected comparison includes the formatted error and islands result.
All 88 dumps agreed over 72,845,161 bytes. The 327 K tests and Wasm
exports passed, all 44 mutations failed, and both Cargo suites passed.
