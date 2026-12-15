# Worker study

The original dispatch, cancellation, refresh drain, two queries and
settle condition run with one named resource, a recording wake and
deterministic deadline. The probe covers 0, 1 and 2 live tickets,
duplicate cancellation, full and selective refresh, removed sources,
dirty and trailing states, all 64 query flag combinations, and success
on a timeout tie. The private oracle cannot exercise thread timing.
The joined adapter also applies the same completion step when draining
a settled reply after matching a live ticket.

144 assertions passed in six tests per target. Five seeded faults and
all three early returns were detected. The sample rejected 40 of 40.
