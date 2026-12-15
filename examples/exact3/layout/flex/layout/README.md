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
