## For the lead

The aggregate ABI join in oracle/assemble.py includes shared/flow.lsrk
but omits shared/visitor.lsrk. Please add the visitor fragment alongside
flow in integrated() so that the portable binding can call te_visit_line.
Keep the existing all-seams join in oracle/groups.py unchanged.

The audit requires wc -l. Walk now reports 751 and 644. Please use
path.read_bytes().count(b"\n") in oracle/groups.py inventory. The current
split counts one extra field in newline-terminated files.

At the current integration pin, groups.inventory() raises
`AssertionError: .../text/engine/src/bidi.rs`. Three rows in
bidi/coverage.csv use physical counts 1014, 171 and 697. The inventory
uses split("\n") and expects 1015, 172 and 698. The walk group
leaves the other groups' ledgers untouched. Independent of inventory, both the
portable ABI and the combined arena join passed Lean here.

The public Rust tests call both block APIs and the solver. The two
next-line constructors are also exercised in the walk group's driver
probe. If adding those entries to the combined native witness list,
include that probe first. All ten are required by walk/oracle/faults.py.

Walk uses a TeWalkAdvance record for the native cursor and continuation
flag. The public shared layout stays unchanged. Under the shared check,
the fresh group result is in
`$CARGO_TARGET_DIR/exact-text-walk/full/evidence.json`. Please read
that file in groups.check when available. The group check leaves
the tracked snapshot untouched.
