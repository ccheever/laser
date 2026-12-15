# Independent audit response for lists

The audit confirmed all three implementations at rung 2. The three
behavioural findings concerned test coverage. On compiler 91ed8193
the old corpus accepted M4, M7 and M11, each with zero mismatches in
16,190 replies. I added six Rust plan snapshots and extended the rule
calls in the observer. The new corpus has 821 snapshots and 16,440
replies. The matching Rust and K behaviour required no change to
arms.lsrk, inspect.lsrk or cells.lsrk.

## F1. Nested windows

oracle/boundaries.rs compiles two nested virtualized lists. Both
windows can reach the inner arm. Rust gives the outer and inner
arms to nodes 0 and 1 respectively. With an eager inner list both
belong to node 0. The observer records both contextual modes. M4
visits the seeds in forward order and returns owners 0 and 0 in
the first case. Replay detects two mismatches on operation 8.

## F2. Reachend alone

The observer compiles separate Reachstart and Reachend handlers,
each alone on a window, then clears the list bindings for the eager
counterpart. The window has no finding. Each eager list produces
reason 24 at node 0. M7 drops Reachend and changes exactly one
operation 9 reply from [1, 24, 0, 0] to [0].

## F3. Starting order of implied rules

oracle/probe.rs passes an empty vector to cells::rules and, for every
nonempty result, calls it again after an initial content-box rule and
an authored width rule. The observer saves the starting length as
an explicit query argument and the actual appended rules as the
answer. Both replay paths read that argument. Dropping it in M11
changes all 154 replies with starting order 2. Starting order 0
still agrees. A separate K test starts at 4294967294 and crosses the
u32 limit. It rejects checked addition M6 at the raw K boundary.
This overflow is unreachable in the normal Rust caller.

## N1. Cost of enclosing-chain validation

Each query still validates untrusted input. query.lsrk now checks
parent bounds once. Strictly decreasing parent indices cannot form
cycles. For other tables an internal arena holds one byte per node
and marks active and completed paths. Each node enters and leaves
an active path once, so the parent check takes linear time. Failed
allocation, cycles and bad indices reject the query before publication.

oracle/chains.rs checks both index orders at 1,000, 4,000, 16,000
and 32,000 nodes, plus a cycle and a bad parent for each. In one
Linux release run of this probe on the same compiler, the 32,000-node
queries took 1,957,268,820 and 1,906,676,090 ns before the change and
159,913 and 434,312 ns after it. These single observations serve as
diagnostics. The gate checks the answers and untouched output on
failure. Private K tests also cover shared tails, self-loops and
the boundary between a valid 18-word header and 17 words. A new
query mutation exposed the missing exact-length case.

## N2. Mutation control failure

The audit observed an intermittent pristine-copy failure on Darwin.
Its cause was uncertain. The full check now finishes all primary
Laser work before starting mutations. Every pristine copy and every
mutant gets its own cache and temporary directory. The pristine gate
is mandatory and has no retry. Cargo may run alongside the two
mutation workers. The check discovers all private K tests, verifies
the number against the exported functions and runs them after replay.

oracle/audit_faults.py applies each surviving edit to a fresh copy.
The M0 control must pass. M4, M7 and M11 must fail with the expected
operation or argument in the replay diagnostic. M6 must fail in
test_cp_lists_rule_wrap. A build failure cannot satisfy these checks.
The full check also runs kmutate on each of the ten handwritten files.
See evidence.json for each campaign and mutation-survivors.tsv for
the equivalences.

## Coverage

coverage.csv retains a single complete rung 2 row per source, covering
1,255 lines. There are no partial or untouched files in this group.
The census failure in stock Rust prevents rung 3. REPORT.md records
the integration results. The port uses base snapshot 006, verified
against the shared snapshot during the check.
