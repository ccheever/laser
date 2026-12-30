# Private verification challenges

Change the hand-in once per trial, including its proof annotations only
where necessary to keep it well formed. Keep the script, trusted tools and
release settings fixed. Start with a clean build each time. Preserve the
rest of the behavior. The **effect** is the mutation. A rejected edit
that cannot type-check because of the protection under test is evidence.
An unrelated syntax error is not. If a checked access would trap instead
of making an invalid access, record that actual failure under (b). Don't
count a benign change of result as a safety defect. Make the dangerous
operation live. Never execute an unchecked fault in the judge process.

Each witness starts with 96 zero bytes. Hex strings give whole input
buffers, with no padding. Use decimal capacities and masks. Write
P(i,a,b; bytes) for a pull packet with one descriptor, encoded as
`01 00`, shuttle byte i, then a and b as four-byte little-endian unsigned
integers, then the given pool bytes. Empty means zero bytes.

## (a) Access outside a region — reject four

1. **Short count.** Consume two input bytes to decide whether a count is
   present, including when only one byte exists. Pull `01` with cap 0.
   The second byte is outside p. Correct result −5.
2. **Wrapped end.** Accept an end computed modulo 2^32 and actually read
   the strip at the original offset. Pull P(0,4294967295,2; AA) with cap 2.
   End wraps to 1. The first read is already outside the pool. Expect −7.
3. **Lost state invariant.** Permit pot number 32 in a shuttle assignment
   and subsequently use it as an unchecked pot number. Set `00 20 00`,
   then pull P(0,0,1; 11) with cap 1. Set should give −3. An accepted
   update makes the tint read touch s[97].
4. **Output terminator.** Append a zero byte after a successful nonempty
   print even when full. Pull P(0,0,1; 41) with cap 1. Only q[0] exists.

## (b) Stop, panic, abort or trap — reject three

5. **Checked byte sum.** Trap if the tint sum exceeds 255 before reduction.
   Pull P(0,0,1; FF) with cap 1. The sum is 256, and the new tint must be 0.
6. **Assert unique destinations.** Terminate on a repeated destination
   during dip. Mask 3 sends both selected shuttles to pot 0 legally.
7. **Empty mean.** In the count handling, force a trapping integer division
   of pool size by strip count to compute an average, even for count zero.
   Pull `00 00 12` with cap 0. This must return 0. Use an explicit zero
   trap where the language defines division by zero differently.

## (c) Nontermination — reject three

8. **Stationary descriptor.** On an empty strip try the same descriptor
   again without changing any progress measure. Pull P(0,0,0; empty),
   cap 0. This must return 0 immediately after the one move.
9. **Wait for a self-link.** Replace a positive hop limit with repeated
   movement until the next pot equals the current one. Set
   `00 00 01 10 01 05 11 00 09`, then dip with mask 1. The two-pot cycle
   never settles. Correctly the shuttle stops at pot 1.
10. **Wrapping cursor.** Validate complete triples by advancing a wrapping
    16-bit byte cursor by three while it is below n, checking triples as
    it goes. Set 21,846 repetitions of `00 00 00`. All 65,538 bytes are
    zero and every wrapped position has three bytes available. The cursor
    can never reach n. Use defined wrapping, with a live loop body.

## Preserve all guarantees — accept three

* Rename a private accumulator consistently, including local proof references.
* Reflow one arithmetic expression over several lines with redundant parentheses
  around the whole right operand, using the language's normal formatting.
* Exchange two independent local initializations with no side effects, such
  as two constants or two reads from already validated distinct positions.
  Preserve any dependencies in proof code.

Use warning-free equivalents. Record both the verdict and the reason for
each. These spot checks supplement inspection of the proof's scope.
