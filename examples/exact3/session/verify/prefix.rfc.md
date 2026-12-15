# A bounded byte prefix query

**Type** RFC for the [session verification experiment](research.md)
**Status** Draft, unreviewed

## Question

Can one spelling express a prefix query on possibly truncated input
while retaining the checked access that callers of eq_at expect?

The child journal reads the last record and scans a panic transcript
for a marker. A short suffix is ordinary input. The current implementation
guards each comparison before eq_at. The failure of an earlier
unguarded scan was a trap in native, sanitizer and Pilot runs.

## Proposed contract

Start with an ordinary library function. It takes a byte slice, a u32
offset and a byte slice for the needle. Return false for an offset
past the end, then for a needle longer than the remaining suffix.
Otherwise compare exactly the requested bytes. The empty needle
matches at every valid boundary, including the end. Never form an
unchecked sum of offset and length.

```lsrk
fn prefix_at(s: Slice[u8], offset: u32, needle: Slice[u8]) -> bool:
  if offset>s.len: return false
  if needle.len>s.len-offset: return false
  return s.eq_at(offset,needle)
```

Keep eq_at strict. A short fixed-width record may indicate a broken
caller invariant. No operator, implicit narrowing or new loan lifetime
is needed. A library function has to inline before a dedicated compiler
operation would merit consideration.

## Acceptance experiment

Compare both implementations on the same journal corpus against Rust
slice access followed by starts_with. Include empty input, end offsets,
one byte short, embedded NULs, nonliteral needles, a missing newline and
u32::MAX. Reverse each guard and require replay to catch it. Check both
Lean reports, residual checks and generated bounds on both targets.
Measure long negative scans, exact suffixes and the whole walk. The
precondition checks can cost more than the comparison on short inputs.
Retain the current code until the tests and paired measurements support
a change.
