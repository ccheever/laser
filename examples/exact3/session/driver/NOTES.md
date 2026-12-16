# Driver handoff

Use sources.order. The driver imports the lead's types, shared/hits.lsrk
and unmodified base 007. The joined checks and driver archive also
provides the Contract debug formatter. The group replay renderer takes
zero arguments. Its optional switches reproduce older mutation inputs.

## For the lead

Please have checks refresh vendor/contract/syntax/members/test_steps.lsrk
from the current Contract source. Audit F1 reproduces at 31a620780c.
Driver uses that current file in a private staging copy until they match.
The checks stage still verifies each upstream dependency.


Please add driver to the replay branch with checks in oracle/suite.py.
In oracle/index.py::prepare expose checks/, shared/ and oracle/ as
siblings of driver in scratch. The K-only build uses types.lsrk and
shared/hits.lsrk. Keep shared/hits.lsrk next to types.lsrk when staged.

The joined build at aa4e82d684 fails with and without driver.
origin/policy.lsrk line 44 calls ses_under_root(root:, dir: path).
transport/directories.lsrk line 126 now requires an editable
SesTransportRoot and the root_end, dir_end and available flags.
Please reconcile that caller with the streamed transport operation.
The compiler reports that ses_under_root mutates scan and requires
an explicit edit argument.

The launch interface is published. Please expose the shared Started
and Handle references for start_chosen, close and join once the
implementations land. For the client projection we still need stable
Step, Event, Answer and text payload references that survive a reader
call. SesDriverEvent and SesDriverCursor are local operation state,
with the original Step and Answer retained only by the caller.

Keep the Notes app fixture and assertion unchanged. The group check
compares package failures by name and keeps raw suite status separately.
A successful comparison alone cannot establish rung 3.
