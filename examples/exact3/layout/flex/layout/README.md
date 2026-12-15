# Flex layout and saved columns

This group starts with src/resume.rs. The hot and cold paths are still
in progress. Run `./check.sh` for differential and linked checks,
`./check.sh mutate` for the extra fault sample and `./check.sh bench`
for the saved column comparison.

| Rust | K |
|---|---|
| column, item and contained | fx_column, fx_resume_item and fx_contained |
| Resume::new and the Resuming trait | fx_resume_new, fx_resume_index, fx_resume_check, fx_resume_place and fx_resume_finish via fx_resume_step |

The saved child list is an API owner. The scalar portion of FxResume
has seven words, including the two halves of a signed cursor. K owns
the first edited row, end, number of decisions, next placement index,
solved index and cursor. The input lends style and fragment fields and
the API's generation-checked previous answer. K tests eligibility and
containment using the vendored graph overflow calculation. It writes
the queue key and capacity hint or an offset for a retained fragment.
The host appends the resulting row to the backing store.

K chooses the source of each child from a saved tail, a retained row
or a new solution. A placement emits an offset and a replace or extend
request. The existing API list applies the requested edit and performs
its normal copy-on-write and reference transfers. K stops at an unchanged
tail. A missing answer or unrepresentable position returns restart.
Restart discards the draft and all its holds. Final publication takes
the list by value and returns height and both optional baselines.
Cancellation drops the list. No borrowed fragment is retained in K.

The observer constructs valid prior runs by retaining real arena
fragments in the scratch API's observation cache. Dropping the cache
releases those holds. The corpus includes the transaction rollback
and style edit tests and a seeded series of changed ranges, tail
stops and replacements, fresh solutions, invalid candidates and
numeric boundaries. Results, state after each call and storage effects
are checked on all three native arms and Wasm. Authored float inputs
compare bitwise. Arithmetic NaN results would compare by class.

The saved-column checkpoint uses 307 lines of adapter Rust, 496 lines
of Rust observation and timing support and 213 lines of Python and K
replay support. These totals exclude shared tools and generated bindings.

## Initial sizing and line layout

| Rust | K |
|---|---|
| new_with_scratch, can_skip_row_inline, first_phase | fx_layout_start operations 7 and 8 |
| wrap_limit, used_inner, border_size, inner, scroll_axes | fx_layout_start operations 9 through 13 |
| take_scratch, hold_final, take_final, Drop | fx_layout_start operations 14 through 17 |
| add_to_line, collect_cross, pack | fx_layout_line operations 19 through 21 |
| place, include_scrolling_bounds | fx_layout_place |

Initial sizing borrows a container projection and child style facts.
A caller can supply backing for the two scratch vectors. K decides
which capacity to retain, when to take or replace a fragment hold
and whether to retire the held set. The API arena enacts those edits.

The line interface borrows a single line, item and container. K returns
the new line and target, or a cross contribution or a packing decision.
A growth prefix is preserved as two binary64 bit halves. Signed cursor
and margin sums also cross the boundary in two words. Line allocation
uses the returned count. K resolves point coordinates, relative insets,
first and last baseline participation and the visual and scroll bounds.
A donated fragment is released on a failed inset resolution. On success
the K result distinguishes appending a borrowed or already held child.
The scratch API copy exposes the four private bounds for this transfer.
The debug adapter adds K's actual visit count to the budget counters.

Seeded fixtures vary writing mode, direction, wrapping, alignment,
fractional gaps, growth, clipped and shifted children, baseline presence,
retained fragments and ancestor text. Native observers record the trace
while the original Wasm edge assertion runs without a file writer.

## Fragment publication

`fx_layout_finish` derives the border size, physical scrollport,
reachable overflow, padding, border and height proof. It publishes
both baseline slots and the child and out-of-flow list lengths. The
adapter transfers both lists into a single arena insertion using the
request key and provisional revision supplied by the caller.

The browser replay runs all 93 wrap-reverse roots and 84 automatic
margin roots selected by the Rust fixture reader. The observer records
distinct calls, so repeated constraints can share an input. The linked
test preserves every occurrence and every rectangle assertion. When
an inline answer bypasses normal layout, the observer also constructs
the reference layout for its actual input. Inline answers still come
from Rust until the simple group lands.

Through fragment publication the group has 671 lines in adapter Rust,
1,091 in Rust observation and timing code and 716 in Python and K
replay support. The Python totals include the scripts inserting method
bodies into scratch copies. The workload in `line_bench.rs` uses all
four flex directions with wrapping and retained API fragments.
`drivers.py` builds it and the browser workload in shipping, matched
and linked configurations. The matched control uses the previous
K groups and K saved columns with the original line driver. The
duplicate shipping arm estimates noise. All times include startup.
