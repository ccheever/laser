# SVG audit response

Both reviews confirmed all five rows. Neither found an incorrect
unmodified result in the document corpus. The new checks below run
inside `./check.sh`.

* **S-1, class count.** The stock sheet harvest now includes 63, 64
  and 65 distinct classes on one matching selector. The replay compares
  dropped selectors, matches, winners and remaining credits. The 64th
  class is accepted and the 65th drops the selector. The two opposite
  shifts of the cap in `oracle/mutations.py` must both fail. The
  differential example also checks the three complete documents.
* **S-2, duplicate viewBox.** The size vectors include one valid box,
  two different boxes, and a bad first box followed by a valid one.
  The first occurrence wins, even on failure. Both duplicate vectors
  must reject the missing seen check. The same K function now consumes
  one borrowed attribute at a time for standalone Natural::read and
  the XML row stream for document parsing. The native comparison covers
  both the attribute list and markup.
* **S-4, underscores.** The sheet replay accepts `rect.a_b.c-d` and
  `#i_j` and drops the corresponding colon selectors. The two valid
  cases independently reject deleting the underscore exception.
  The native comparison includes the reviewer's full document.
* **S-3, stock fallback.** `trace_calls` observes successful native
  returns in the generated bindings in scratch. The ten named Rust
  probes first pass on the stock library with no K returns. On the
  adapter each must record its own symbol, including distinct mode
  numbers for the three XML probes. The document case also requires
  returns from stylesheet, cascade, presentation, attribute and font
  processing. A correct answer from stock bodies alone misses every
  required marker. The check restores the uninstrumented bindings and
  separately confirms that early returns break all ten probes.
* **Older base.** Copied number and radix from snapshot 006 unchanged.
  Every build checks all six files against the published snapshots
  and requires the newest one. The harness regenerates the comparisons
  from the pinned Rust tree. The K-only path needs no Rust source.
* **Width and dead code.** Removed the unused families wrapper.
  A new private `css::wide_bounds` case passed on Rust and panicked
  in the previous adapter at a limit of 2³². It now lends at most the
  representable credit and subtracts only actual work from the full
  usize budget. Both sides retain usize::MAX minus two. Natural::read
  no longer concatenates keys and values or narrows cumulative offsets.
  The capacity test also failed on the old check at u32::MAX minus 191.
  Diagnostic headroom now saturates and the scanner accepts lengths up
  to u32::MAX. K checks the diagnostic length before publishing a span.
  The tests exercise both sides using lengths, without a 4 GiB allocation.

## Audit at aa4e82d684

* **S-5.** The Rust harvest tokenizes
  `<svg><rect opacity='57%'/></svg>` and records the result of the
  original presentation function. K must produce exactly `0.57`
  before style conversion can round it. Substituting multiplication
  by 0.01 now fails test_svg_audit_0. The whole document also runs
  through the native comparison.
* **S-6.** The same path reads
  `<svg><text font-size='0px'>x</text></svg>` and expects `0`.
  It also checks negative zero and a negative length. Changing the
  lower bound to reject zero now fails test_svg_audit_1.
* **W-6 applied to SVG.** Each of the ten entry probes now checks
  a deliberately altered successful binding reply. For example,
  changing the decoded byte for `&amp;` must produce a question mark.
  Computing the changed result and then delivering the original
  Rust answer fails at every entry. The existing marker and
  early-return checks remain independent.
* **Shared files.** All six base copies equal snapshot 007, including
  number and radix named by the stale list. The checker compares
  each file with the newest published bytes. The numeric records
  copy now includes NumAction unchanged from its provider.
* **Large documents.** K now reads the input in pages, preserving
  markup, line breaks and raw style charges. A sparse 4,294,967,341
  byte document compares sniff, header attributes, root and lowered
  operations with Rust. Text after the hole is required in the result.
  The text and CDATA comparison covers 50,331,694 bytes. The scanner
  also runs at 113 small page sizes on both valid and malformed cases.
  The first paging sweep found three missed boundaries. Probes for
  byte 0x80 and offsets at the start of a row and on the semicolon of
  a reference now reject the three substitutions. Further probes
  keep an ampersand in a comment out of entity state, distinguish
  start rows from text and check an empty offset array before the
  nonempty searches. The final four 40-edit sweeps had no survivors
  or timeouts.
* **Paging regressions.** Closing an inner style element previously
  let the pager skip bytes of the outer stylesheet. K now tracks the
  outermost style depth. The generated comparison requires the stock
  error for an over-budget outer style. It also checks a 4096-byte
  prefix ending inside a scalar and the different processing
  instruction endings used by sniff and XML. The small-page suite
  includes the short comment and processing instruction endings
  accepted by Rust and a mismatched end tag with interior whitespace.

Individual unsplittable fields, the compact XML and working arrays
are still bounded by u32. A document whose retained markup exceeds
that bound can still be refused. No Rust parser handles that case.
The kernel style provider continues to construct the actual StyleProps.

## Additional mutation work

The updated replay covers empty and split UTF-8 attribute spans, a
trailing invalid viewBox token and a numeric reference that would
overflow without the early Unicode range check. The decimal and hex
overflow examples also run against stock Rust. The earlier samples are in
`oracle/km/update5`. The table in `mutation-survivors.tsv` explains
equivalent substitutions, including those from previous samples.

In a separate scratch substitution I restored all five stock source
files while keeping the generated bindings available to the checker.
The ten public assertions passed. The required marker check rejected
this replacement at all ten entries. This reproduces the S-3 failure
mode without editing the reference tree.
