# Button and clamp controls

Run `./controls/check.sh` from the crate directory for the ordinary
suite and the ignored million-line comparison. Run
`./controls/check.sh million` to repeat only that comparison. The latter uses Cargo's test profile at
optimization level 3 with debug assertions, because the Rust test
module is gated on those assertions. The original job, poll timing
threshold and line count run in both builds.

The control call takes 24 little-endian words and fills 16 response
words. All indices and counts in these calls are 32-bit. The remaining
line count, revision and node keys each travel in two words. A false
return means the adapter offered a short view or unknown tag. A valid
request can return a named refusal, pending work, a question or a
completed layout.

| Operations | K decisions |
|---|---|
| 0–6 | Button style, fit eligibility, first offer, measured widths, baseline, label policy and deferred refusal |
| 7–10 | Owner flags, ancestor and flex baseline checks, column contexts and the label walk |
| 11–15 | Line-limit eligibility, size propagation, descent and child completion, line accounting |
| 16–20 | Leading image, shaped ellipsis, pass routing, revision, clamp and size bounds |
| 21–23 | Forget a pass, refill a line batch, reserve or rebuild a table |

The job owns one shared size table. The adapter provides storage and
holds the typed fragment, glyph, tree and callback loans. K uses the
vendored base map for keys that include both the node index and generation.
`lb_clamp_change` returns the old value, absence or a new storage request.
`lb_clamp_move` rebuilds live entries and validates the count before
publication. A clamped pass erases its keys when it finishes or is
dropped. A cancelled search releases the retained natural fragment.

The K frame consumes at most 64 line records per line-reading charge,
including when the last record has a following block. K pauses before
descent if the budget is exhausted. It rejects a nested or constrained
path before installing edits. The adapter dispatches the resulting calls
to the arena, solver, shaper and job budget.
