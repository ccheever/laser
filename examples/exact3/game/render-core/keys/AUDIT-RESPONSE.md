# Render-core keys audit response

The review examined 9103dc16d5. The fixes start from 31a620780c.
The local check uses the ordinary crate join and an unmodified Exact3
test tree. No test filter excludes the Bun registration check.

## F1 · Nested comment opener

Seven more inputs in oracle/reference.rs produce 15 new Rust span
and EOF vectors. For `/* /*/ x */ y`, the first call must return EOF.
For `x /* /*/ */ */ w`, Rust returns (0,1), (15,16), then EOF. The
neighboring cases vary whether the inner opener overlaps a potential
closing delimiter, and whether each level actually closes. The K
tokenizer already agreed with Rust, so its implementation is unchanged.

The generated comparison now varies the suffix between the two audit
patterns, a closed inner comment and a control. In a scratch copy I
changed the nested opener advance from two bytes to one. The replay
failed in laser_test_rc_token_0 and the generated comparison failed
on the first input, seed 9600575374594121554. The committed check
runs the fast control before and after seeding T3. It requires a
token-test failure on the changed copy. A failed build earns no credit.

## F2 · Shared manifest

oracle/audit.py checks every group's submitted paths, ownership, file
kinds and line counts against the pinned Rust bytes. The keys ledger
must use wc -l. The older inventory counts the final empty row in
newline-terminated files. Only the verified discrepancy is translated
in scratch for the lead's manifest. All original ledgers are restored
in that copy after integration. At this revision ten keys rows and
eight values rows needed translation. As a negative control I set the
faults.rs count to 236 in a disposable fixture. Validation rejected
it against 237 actual newlines and 238 inventory rows.

The lead owns the inventory and common reader. NOTES.md requests the
same convention there. The standalone keys check works independently
of that change and never edits another group's tracked files.

## F3 · Pinned Bun

check.sh puts `$HOME/.bun-1.4.5/bin` first for integration, verifies
the version and reports the prerequisite immediately when missing.
An existing 1.4.5 on PATH works without that directory. No install or
skip is performed. The runner checks for a passing
every_test_file_is_registered in Cargo's log and records the actual
Bun version in rung 3.

## G1 · Prelude

The 4,720-byte constant remains committed as K. The check compares
its bytes with the prelude from the linked Rust crate. Neither Rust
source nor a generator is needed to build the K library.

## G2 · Large shader source and result

The shader adapter queries K for its header length, then lends no more
than 65,536 bytes per rc_assemble call. It retains the first K header
and takes the source bytes written by K on every call. The total size
is a checked host-sized sum. The final UTF-8 check runs after joining
all parts, so a scalar may cross a part boundary.

The regression test includes the actual adapter and enforces a 71,000
byte input and output limit around the real generated binding. With
this same limit the old adapter failed with OverflowTrap and the new
one passed 22 plain and timed cases against Rust. They cover both sides
of the output and input limits, exact multiples of a chunk, a four-byte
scalar straddling the cut and a 1 MiB body. No multi-GiB allocation
was attempted on the shared machine.

## G3 · Reusable replay

oracle/check_replay.py preserves unit.lsrk, tests.lsrk and tests.wasm
from the first accepted baseline before fault injection. It restores
them even if a later directed check raises. It then passes the original
work directory to oracle/mutate.py for the T3 control. The separate
clean replay path also stays available while the faults run.
