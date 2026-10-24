# Pilot: a decreases clause that calls its own function recurses until stack overflow instead of failing the descent check

**Status:** Closed
**Resolution:** Checker rejects owner re-entry from function-level clauses and unconditional ghost/loop invocation paths with E_SPEC_RECURSION; callback targets are resolved on each call edge and guarded recursion remains accepted.
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-24

[observed] A function decreases clause can re-enter before establishing its
measure and overflow the host stack. P63 rejects function-level
requires/ensures/decreases re-entry and unconditional ghost/loop re-entry,
while accepting potentially terminating paths behind base cases. Properties
and tests cannot be re-entered and skip the recursion walk.

[observed] The checker follows actual invocations with callback bindings local
to each call edge. Passing an unused owner callback is accepted; invoking it
from a function-level measure is `E_SPEC_RECURSION`. Unknown invoked targets
on a walked path are `E_UNSUPPORTED`. Fixtures under
`tests/conformance/specification/` pin the original owner-recursion refusals
and the Sol/Fable round 2 accepted callback, call-site isolation and guarded
recursion programs. `callback_known.lsr` and `callback_callsite.lsr` also pass
Pilot/C/Rust lockstep; native function measures remain outside the subset.
