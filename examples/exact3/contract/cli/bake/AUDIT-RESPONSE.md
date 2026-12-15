# Bake audit response

The independent audit confirmed four complete source files at rung 2.
Three partial sources still depend on Rust for live evaluation, style
publication and the layout job. Three Rust test files have incomplete
end-to-end K replay. [Coverage](coverage.csv) records the ten rows.

## F1. Backward and self conditional branches

I added the two-resource Rust cases before editing K. The old code
returned `00 00` where Rust returned `00 01` on the reported action.
The old three-arm run passed 1,207 of 1,213. Six tests failed across
JumpIfFalse and JumpIfNone at targets 0, 9 and 10. Wasm also reproduced
the mismatch. These cases deliberately bypass Plan validation.

[clock.lsrk](clock.lsrk) now keeps the preceding instruction's offset.
For a target at or before the conditional, the scan starts with that
predecessor. A forward scan advances the predecessor at each decoded
instruction. Only a decoded instruction can start the else arm.
[branch_cases](oracle/harvest.rs) tests both opcodes with eight targets
each. The `clock_back` fault restores the old predecessor. The m4 change
from strict to inclusive comparison returns the same target at equality,
as explained in [the survivor table](mutation-survivors.tsv).

## F2. BindLocal under a dated branch

The same probe supplies the reported LoadDerive, JumpIfFalse, Pop,
BindLocal, LoadLocal, StoreSlot sequence and the JumpIfNone variant.
At target 11 BindLocal lies outside the interval and the result is
`00 00`. At target 12 it is inside and the result is `00 01` despite
Pop clearing the current statement. The `clock_local` fault removes
the branch condition exactly as m3 did. The generated run also varies
action bodies, nested branches, targets, local loads, truncated code
and arbitrary opcodes.

## F3. Fractional viewport formatting

[lint_cases](oracle/harvest.rs) runs Rust's lint on a zero-size press
at (0.75, 0.6) and checks the full diagnostic, including `1×1`.
The other cases include the binary32 neighbors of 0.5, the last
value below 1, and half-integer ties. The `fraction` fault moves the
exponent cutoff from 126 to 127 as in m7. Generated viewports now
include arbitrary bits and values throughout the interval [0.5, 1).

## F4. Other unguarded boundaries

* **Scroll extent (m1)**. The [frame probe](oracle/probe_walk.rs)
  supplies a child ending at 10 pt. Each of 9.5 and 10.5 pt is tested
  at equality and at the adjacent binary32 heights on both sides.
  The original Rust lint receives these frames through a recording
  layout callback. The `half_point` fault includes both endpoints.
  Kernel operations also construct List nodes with absent, false
  and true virtualization. This reaches the m8 arm even though the
  source compiler rejects an unbounded virtualized list. The
  `list_lint` fault removes List from dispatch.
* **Field overflow (m12)**. [The K guard](oracle/guards.lsrk) checks a
  zero-length field span at the end, a length or offset one past it,
  and offset 1 plus length 0xffffffff. The `field_wrap` fault changes
  validation to a wrapping addition. Wasm also tries the malformed
  loan through both public shape validators.
* **Accessibility text size**. Both Boolean and numeric fields now
  have Rust vectors at 20.999998, 21, 21.000002, negative zero, both
  infinities, maximum finite binary32 and NaN. The named faults
  `viewport` and `font_scale` change the threshold and divisor.
  Generated fonts cover arbitrary bits. At round 142 a signaling NaN
  converted to different NaN payloads. The comparator checks the full
  one-field numeric record header before comparing NaNs by class.
  Other payloads and signed zeros remain byte-exact.

## Additional work

The generator varies shape field names, types, elements, field ranges,
resource names and sources, and composes grant strings from tokens and
whitespace including near misses. The sparse-ID concern is covered by
a Rust tree with IDs 17, 42 and 0xfffffffe and a missing root. The K
walk searches sorted wire IDs and uses space proportional to the loan.
The first adapter edit accidentally added a word to layout requests.
Eight failing request vectors caught it. The two-word request rows
were restored before the expanded replay.

The tree port now resolves component fills and caller frame prefixes.
The layout port now selects leaf sizing and default canvas dimensions.
The Rust probes extract the original selection blocks into the oracle
only. K implementations and vendored declarations are checked in.
The K build needs no generated Rust data. The check scripts take
their paths from the environment, and verify that vendor/base/text.lsrk
equals the newest base snapshot, 006. The stale list has no bake entry.
