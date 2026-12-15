# Flex layout and saved columns

This group covers saved columns and both parts of the layout driver.
Run `./check.sh` for differential and linked checks,
`./check.sh mutate` for the extra fault sample and `./check.sh bench`
for saved columns, wrapping, position and browser comparisons.
The optional FX_CONTROL_JOBS setting runs one to four fault checks
concurrently in separate temporary directories. The default is one.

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

## Stepping a layout

| Rust | K |
|---|---|
| measure_base, ask_cross, ask_place | fx_layout_choice 24–26 |
| end of base sizing, line setup, cross and placement progress, finish eligibility, begin_cross | fx_layout_advance 27–32 |
| credit, discovery, admission, reservation, empty boxes, single flexible child, fit retries and returned base size | fx_layout_dispatch 33–41 |
| inline size question, answer and gap | fx_layout_inline 42–44 |
| text and resume checks, minimum and fit answers, descendant and saved column progress | fx_layout_cold 45–54 |
| position, forward_descendant and resolve_positioned | fx_layout_position 55–59 |
| PositionedBox initialization, questions and offsets | fx_layout_positioned 60–61 |
| pop_next_ordered_item and insertion | fx_layout_order 62–63 and fx_layout_dispatch 36 |
| SmallLines, step and BaseFitAnswer selection | fx_layout_route 64–66 |

The caller retains the ABI buffers between steps. K selects an
action from the active phase and decides which action must pay for
work. The linked adapter calls that action and applies its result to
the backing fields. The cold loop and saved column walk each charge
before taking a step. The two resolution owners already expose a
single-step API. A failure or an exhausted budget ends the call.
The question tag determines whether the caller needs an intrinsic
answer, a measured child or a final fragment. Unknown optional
observations use a separate value. The replay starts the choice
operations with empty observations and checks that K asks for every
observed value and no others.

The first line occupies a single slot. K chooses that slot or an
index in the overflow array. A stable heap holds nonzero orders.
Each heap row has a signed order, unsigned discovery index and both
words of the key. K reports the required backing capacity before an
insertion. Rust provides the requested allocation, keeping the live
prefix, and retries. The removed row moves beyond the live prefix
so the adapter can deliver the original key. K compares the heap
root with the ordinary source queue at each removal. Pending
out-of-flow entries also use K source queues. A live queue stores
slot indices in arrival order and a spare queue recycles the indices
of consumed entries. The backing records are copyable API values.

Positioning uses the API's static offer, static offset, forwarding,
length and scroll functions. The local PositionedBox implementation
covers the part of the block dependency reached from flex. It owns
the measured offer, physical insets and margins, fixed sizes and
the transition from Start to Shrink or Place. The adapter supplies
the layout tree and arena observations and forwards the questions.
The block observer exposes raw fields in a separate scratch copy.
The linked flex path does not call the block positioning algorithm.

At the driver checkpoint the group contains 1,517 lines of Rust
adapter files and templates, 2,257 of Rust observation and timing
code and 1,805 of Python orchestration and K replay. These are
scaffolding. The Python total includes the scripts that insert
binding calls in scratch copies. The observer includes the raw
views. Generated bindings, shared tools and the port are excluded.

The phase timing driver uses a 48-child wrapping container. Twelve
children are absolutely positioned. The others have mixed signed
priorities. The caller offers nine steps at a time, supplies identical
child completions to each arm and checks a hash of question keys,
offsets and budget charges. The browser and line drivers use the same
four comparison arms and rotate order after each pair.

## Check results

The reference suite contributes 67 cases. Sixteen supplemental cases
cover internal state and failure boundaries. The combined trace has
191,150 distinct comparisons, replayed in 1,863 native blocks and
as a single Wasm stream. Each native block runs under native-o3,
native-asan-ubsan and pilot. Lean approved 2,726 of 4,739 sites on
each target. The other 2,013 retain runtime checks.

Every one of 168 explicit faults failed its replay. Across the staged
development runs each of the 14 implementation files had 40 sampled
faults with seed 1. The [result table](oracle/kmutate.tsv) records
554 rejections. The [equivalence notes](mutation-survivors.tsv)
cover the other six. For the two comparisons on positioned.lsrk
line 19, a separate probe changed each one individually. Changing
the static rectangle test failed. Changing the redundant presence
bit on a temporary containing block passed all 191,150 vectors.
