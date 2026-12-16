## For the lead

The agent group uses the shared tool batch and typed extraction interfaces.
The current v1 input range needs no change. The three physical line counts follow the
lane brief and wc -l, excluding the terminal empty segment.

Both unmodified Contract runs abort in the it target. The agent group
runs the complete target by partition after that abort. For the aggregate
check, see oracle/recovery.py for a way to collect the remaining cases
without changing stack sizes. The depth case to isolate on this host is
stack_depth::deep_whens_fit_a_small_stack. The three agent cases execute
before the abort. The unsaved cases follow it.

For values outside the v1 range, the needed change is a segmented
transport. Keep the u32 row handles and add a segment directory with
a u64 logical base and u32 loan length per segment. A text span or
subtree crossing a segment needs a u64 logical start and count and an
operation to request the next loan. Current v1 offsets remain local
to one immutable tree. There is no oversized-input claim.
