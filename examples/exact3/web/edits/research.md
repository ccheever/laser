# Paint edit study

## Representation and ownership

This is a partial port. The reference retains one CSS record per site or an
ambiguity marker, a set of readers per binding, and a dial-to-token map.
The K version stores ordered sparse pairs of site and payload handle.
It uses zero for ambiguity, keeps equal observations unique and never
resolves a conflict by taking the last value. K binary search returns
either a present offset or a complemented insertion point. Only the
preparation may grow this index. A paint patch replaces existing payloads.
The adapter supplies storage and drops the displaced Rust strings and
ranges. The design owner still pins the accepted Arc. Finishing an
insertion retires that baseline because binding numbers have moved.

For readers, rows arrive ordered by site. An arena indexed by binding
stores the last site seen, which deduplicates repeated declarations at
one site. K intersects this edge list with the proof bitmap and refuses
any unaccounted change. It compares raw code operands when string IDs are
stable. With different pools, it reads the plan owner's opcode layout
and compares string operands by content. It compares numbers by bytes,
including the sign bit of zero. K sorts string spans for the common
universe and charges each binding once against code-use counts. Repeated
uses left over must compare equal at their old offsets.

For the omitted foreground path, K checks source coordinates, declaration
and alias provenance, filters readers by dial, masks literal theme entries
and walks each node's two binding lists. It remembers the following old
binding for insertion before the next declaration. The serializer for a
range shift emits ordered text and numeric map events. The host passes
those events to the serializer building the containing design object.

## What still runs in Rust

* Edits borrows the compiler's Plan. The loan contains the code, strings,
  binding shape, node ranges, themes, slices, interactive looks, code uses
  and kernel or mode facts. The adapter still materializes normalized
  Plan clones from K masks, invokes encode or structure, projects JSON
  sites, and assembles result objects. The normalized byte images are
  not independently reconstructed from the full Rust plan in K.
* The K surface does not implement mode::read, mode::leaf, control tuples,
  the kernel's shadow grammar or the motion transition grammar. The
  adapter supplies these facts from sibling owners. The enclosing
  census and plan own the control accumulator, paired-paint bit and
  ordered rule set. The adapter supplies some refusal text and the
  test-only seed hooks. Edit timing probes are absent.
* The supplied web interface has descriptors but no shared owner that
  resolves the Plan, mode, design and census handles used here. The
  adapter is scaffolding for the missing owners. It is too substantial
  to treat the partial rows as thin forwarding. These are integration
  gaps, not claims of a compiler limitation.

## Dependencies

The order file lists the unchanged base snapshot 006 files for text,
radix, number and the u64 table, Contract syntax's lexer, the required
number and color modules, and plan/code/layout.lsrk. The standalone join
chooses the color owner's x86_64 tie rule on that architecture. Only
arm64 was tested. K source contains the pinned slider stylesheet and
the Contract lower part table. The local part_value and component logic
in paint_parts.lsrk covers the inputs used here. The lower tree did not
expose these functions. The remaining local helpers are a UTF-8 trim,
a checked append and a merge sort over string offsets.

## Authoring and validation

Joining declarations requires normalizing leading tabs to the two-space
indentation used by the lexer. Sources in vendor stay byte-identical.
The sibling import check uses the frozen WebSpan and WebPaintUpdate.
A separate source assembly for the oracle shares private helpers with
tests. Splitting the newline and omitted-reader loops made the Lean
cutpoint proofs tractable. Residual checks stay enabled.

The private capture module is added to a scratch copy. It calls the
unchanged Rust bodies and records rule sets, components, mode facts,
literal and provenance answers and plan projections. Range capture
includes replacements from the integration tests. Exact set membership
and cardinality are checked, while the parent set owns sort order.
The plan replay observes masks and binding IDs at the proof boundary.
The actual publication comparison, the entire app corpus and the edit
sequence are native integration evidence only. They are not represented
as full state traces under Pilot. This is why the test files carry no
rung credit. Native generation supplements those vectors with one million
cases each for shifts, literals, component splits and part admission.
The generator compares admissions for part values, not all generated CSS
bytes. Motion and shadow parse predicates in that comparison come from
the same external owners as the adapter.

The original mutation sample missed adjacent insertion, leading spaces
between colors, malformed reader IDs, equal theme values, slice mismatch
and missing mode reads. Additional oracle rows and private tests exercise
these cases. A later sample also missed insertion on an empty first line.
The added Contract and Forma cases distinguish refusal and a one-byte
shift. Sampling is limited. A kmutate refusal can include a compilation
failure. The additional semantic seeds separately require failing tests.

## Failed checks and limitations

The reference and adapter disagree with the full-preparation assertion
at accepted.rs line 207. The observed CSS is `opacity:0;` and the
assertion expects `opacity:-0;`. The isolated changed-binding proof
does keep the sign bit. The full writer is outside this group.
Other web and routes failures include stale publication records, browser
tests and local socket use under the offline runner. The failure directory
contains the linked and stock output. Equal panic locations do not prove
that the two implementations share every internal cause.

During the bitmap rewrite the private proof test saw six slots where it
expected two changes. The adapter now reports the count of marked slots.
An intermediate corpus run also reported `node-style records differ`
on the feed fixed-shadow candidate at corpus.rs line 403. The final run
passed, as did 20 repeated trials of that input. The cause of the
intermediate mismatch remains uncertain. Earlier doctest linking lacked
the rustdoc --extern flag. Two routes fixtures assume the workspace target
directory exists even with an external Cargo target. The final runner
creates it under each scratch mirror.

No rung 3 claim follows from these runs. The signed-zero assertion remains
unchanged. Even a green suite would still require the outstanding owner
work and broader three-way state replay.

## Baseline

Nine alternating pairs of 10,000 equivalent opacity edits gave a median
of 5,140,542 ns for Rust and 12,143,375 ns for K on this arm64 host. The
K path took 2.36 times as long. Both ran in one process with a peak
resident size of 2,523,136 bytes. This measures the native ABI and fresh
lexer scratch allocation on every K call. It does not isolate either
implementation's memory or predict end-to-end publication time. See
baseline.json for the individual pairs.

The intermediate failures and the lead join diagnostic are preserved
in oracle/failures/intermediate.txt. The integration negative control
deliberately disables K shifts. An original test observes eleven retained
style rows instead of one. Restoring the K library restores the expected
one row. This control establishes a runtime connection for the range
path. It does not establish independent ownership of the remaining host
work.
