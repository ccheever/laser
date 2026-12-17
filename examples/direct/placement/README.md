# Relocate a live value

The [portable decoder](decode.lsrk) uses the first word as a seed.
It overwrites later words with their inclusive XOR until a zero
input stops the loop. Failure retains the edited prefix and the
untouched suffix. A zero result of an XOR is legal. The public
caller keeps its original signature.

In the [Arm64 listing](decode.lsrm), change `place carry = x2`
to `place carry = x9`. The three affected sites are the seed
load, XOR and store. The author chooses the location. The checker
requires a reaching definition by that name on every incoming
path, even when it sees a raw register use between named ones.
Try using `lsr w9, w.left, #0` before `b.ne loop` with the x9
assignment. That write would destroy the next iteration's carry.
Reusing x2 for status at the end of the original loop is legal.

Only Arm64 machine listings for experimental regions accept these
declarations. Declare a name before using it. A physical register
can change names between instructions. A single instruction or
helper call can give it only one name. `op` bodies keep their
existing formal operands. Use bare `v.name` in a helper call.
`rowaddr` has an implicit raw base. Write the explicit `add`
when the base itself has a name. Existing physical assertions
about rows, accesses and preserved registers stay physical.

## Reproduce

Use the [Ibex3 toolchain](../../ibex3/bytecode/adjacent.md#reproduce)
on Apple Silicon with the pinned Lean checker. Run at the repository root.

```sh
work=$(mktemp -d)
d=examples/direct/placement
cargo build --offline --release --bin laser
rustc --edition=2024 -O "$d/oracle.rs" -o "$work/oracle"
"$work/oracle" >"$work/prefix.cases"
sed 's/carry = x2/carry = x9/' "$d/decode.lsrm" >"$work/x9.lsrm"
sed 's/status = x4/status = x2/' "$d/decode.lsrm" >"$work/reuse.lsrm"
for body in "$d/decode.lsrm" "$work/x9.lsrm" "$work/reuse.lsrm"
do
    target/release/laser query region "$d/decode.lsrk" "$body" --json
    target/release/laser test-region "$d/decode.lsrk" "$body" \
        --replay "$work/prefix.cases" --caller decode --exact-body --json
done
cargo test --offline -p laser-pilot region::tests::placements
cargo test --offline -p laser-cli --bin laser placement -- --include-ignored
```

The [Rust oracle](oracle.rs) checks the status and all output words.
`required_names` in a query reports live names at the instruction
entry, including any raw use of a tracked location. A named
definition may itself need an older value, as with a lane insert.
A bad assignment to the right name can still be wrong. See
[the tests](../../../crates/laser-pilot/src/region/tests/placements.rs)
and [the Ibex3 experiment](../../ibex3/bytecode/placed.md).

## Share a routine

[The pair](shared.lsrm) keeps two live outputs in explicitly named
registers. Each caller requires a different third value to survive.
The [K reference](shared.lsrk) gives the observable result. On
Darwin Arm64 with the repository's Lean toolchain, from the root run

```sh
d=examples/direct/placement
work=$(mktemp -d)
rustc --edition=2024 -O "$d/shared.rs" -o "$work/pairs"
"$work/pairs" > "$work/pair.cases"
cargo build --offline --release --bin laser
target/release/laser query region "$d/shared.lsrk" "$d/shared.lsrm" --json
target/release/laser test-region "$d/shared.lsrk" "$d/shared.lsrm" \
    --replay "$work/pair.cases" --caller checkPair --exact-body --json
cargo test --offline -p laser-pilot region::tests::procedure
cargo test --offline -p laser-cli --bin laser procedure_tests -- --include-ignored
```

In the query, `code` describes the charged expansion. Use
`charged_to_direct` to look up a word index in `proposed_call_image`.
Indices 3 and 14 both map to word 16. The trial reports Pilot visits
by index of the physical BL instruction. Those are counts in the
interpreter. The linked words are checked separately before execution.

[The control proof](../../../llp/0047.010.004-private-calls.rfc.md#what-ran)
addresses the destination and return link. It does not establish
payload equivalence. See [the two Ibex3 variants](../../ibex3/bytecode/outlined.md)
for the same experiment with vector results and a checked caller.
