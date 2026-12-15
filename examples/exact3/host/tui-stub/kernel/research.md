# Kernel study

The reference runs the original dispatch_ibx_prelude with a numeric
value wrapper. The error hook captures its refusal class. The tests
include every opcode, out-of-range arguments, nonfinite operands,
zero divisors, signed overflow, truncation, wrapping and clamp order.
The oracle compares the reference capacity expressions and uses the
original trip and raster completion code with a recording wake callback.
The slow frame limit is checked at 80,000 and 80,001 microseconds. A
failed frame and five slow frames both trip once. A second fault read
must be empty. Actual VM root lifetimes remain a host responsibility.

Initial syntax probes printed `invalid assignment target` for the
multiply assignment, `[LSR0010] mixing operator precedence classes`
for a shift followed by a comparison and `[LSR0002] expected parameter
name` for out. Explicit multiplication, parentheses and dst resolved
them. The final replay passed 27 cases per target, 829 assertions and
six deliberate faults. Each of three entry bypasses was detected.
The sample refused all 40 mutations.
