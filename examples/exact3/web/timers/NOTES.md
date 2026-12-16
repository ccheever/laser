# Timers integration

Join writer.lsrk, turn_work.lsrk, clock.lsrk and wall_time.lsrk after
the shared declarations. Stage unchanged base 007 text.lsrk, number.lsrk
and fields.lsrk. The writer imports text and number.
The three main writers take borrowed scalars and slices. Scalar flags in
the ABI use u8. In packed u32 tables each flag occupies one word, zero or one.
The arguments and ownership are documented in README.md and the declaration
comments. The browser helpers are data in K. No host clock reads are needed.

## For the lead

No changes requested to the shared types. The adapter dereferences the selected
timer view for the current plan. Supply the active walk and the decoded opcode
and operand pairs to web_clock_reads before lowering the body. Supply the
result as the timer_clock scope flag. Preflight before invoking fallible
lowering. Hand off each result once. The wall sampler takes locale tokens
already quoted by the resource owner.

The facts group now publishes web_timers_row and web_timers_empty. Pack
the selected rows including repeats in that order. An empty selection
has count zero. The clock indices name positions in the selected view.
The standalone writer takes this resolved view, with no retained handles.

## Numeric values in emitted scripts

The original web_clock_handoff and web_wall_time_emit functions still
accept u32 descriptors. To preserve large host values, use
web_clock_handoff_wide with pairs of low and high u32 words and
web_wall_time_emit_wide with the offset's high word before the existing
arguments. K checks the addition of each projected field position.
The packed values never select memory locations.
