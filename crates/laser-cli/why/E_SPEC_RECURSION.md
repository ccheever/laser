# E_SPEC_RECURSION

A function-level requires, ensures or decreases clause reaches its owning
function through actual calls. Such clauses re-enter on every invocation.
Ghost and loop clauses receive this diagnostic only when the clause and its
call path are unconditional from owner entry. Base-case-guarded recursion is
accepted; tests and properties have no callable entry and skip this walk.

Callback invocations resolve their parameter from arguments on the particular
call edge. Passing an unused function value is harmless. Unknown invoked
targets on a walked path receive `E_UNSUPPORTED`. Use an independent measure
or helper when a clause would unconditionally re-enter its owner.
