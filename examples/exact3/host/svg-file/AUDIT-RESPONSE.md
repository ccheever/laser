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

## Remaining interface limit

PORTING.md specifies u32 lengths and indices. A single input, result
or working array above that range cannot be represented by these K
bindings. A scan rejects an oversized loan and infallible entry points
require representable individual arguments. The test-only Sheet still
requires representable interned name storage and indices. Rust has
wider usize lengths on this machine. Full documents above 4 GiB were
not run. The two reviews explicitly left the rows at rung 3 with this
limit disclosed. No Rust parser or fallback handles that case.

## Additional mutation work

The updated replay covers empty and split UTF-8 attribute spans, a
trailing invalid viewBox token and a numeric reference that would
overflow without the early Unicode range check. The decimal and hex
overflow examples also run against stock Rust. Final samples are in
`oracle/km/update5`. The table in `mutation-survivors.tsv` explains
equivalent substitutions, including those from previous samples.

In a separate scratch substitution I restored all five stock source
files while keeping the generated bindings available to the checker.
The ten public assertions passed. The required marker check rejected
this replacement at all ten entries. This reproduces the S-3 failure
mode without editing the reference tree.
