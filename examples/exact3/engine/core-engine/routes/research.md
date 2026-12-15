# Route owner experiments

## Live entry selection

The standalone harness compiles the original private covered function
against a five-column Entry fixture and runs 96 deterministic examples.
The engine harvest uses the actual scene rows. Shuffling ties, changing
the selected interval and removing mounts matter independently. Keeping
stable input positions in an index avoids rearranging borrowed entries.
The insertion sort and subsequent scans can take quadratic time.

The first selector run passed the three arms. See evidence.json and
oracle/bench.txt. The benchmark includes flattening, scratch allocation
and output transfer on every K call. The counting allocator sums requested
Rust heap bytes, including bridge buffers. K uses no heap in this function.
Over 5,000 calls the K path asked for 5,120,000 bytes versus 3,200,000 for
Rust on sorted input. Time varies on the shared machine. These short runs
measure the selector with reduced input records and give no evidence of
whole-engine parity. No language change proposed.

## Route and coverage integration

The first portable harvest yielded 32,022 observations. The first native
harvest yielded 29,707. The observer reads stock Entry after projection and
the covered selector after evaluation, preserving all inputs and outputs.
The same input and answer can repeat thousands of times. captured.json
retains multiplicity per case. Whole test reruns retain sequence.

The K provider from exact-route owns transitions, identity changes,
modal dismissal and split layout. It uses a separate archive with a
private prefix to avoid windows' route symbols. The generated bridge
uses the provider's JSON transport. Rust supplies typed table and router
conversion. The stock core-route spelling cache and core-plan session
remain dependency calls. Borrowed core and scene views supply ancestry,
live reader numbers and inert checks. The state geometry and window
broadcast helpers come from those groups. The standalone join selects
their functions from byte copies. The shared graph uses their own join.

The movement key uses the base integer reader. The cache keeps published
orders while forgetting the delta. Its original 40-mutation run missed
two exact-size cases. The new cases hold two seat words and three words
for an empty node set. The two equivalent mutations are documented.
