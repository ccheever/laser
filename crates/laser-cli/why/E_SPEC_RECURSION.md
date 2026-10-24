# E_SPEC_RECURSION

A specification clause or ghost expression calls its owning function, directly
or through other functions and callback arguments. Evaluating that call could re-enter the clause or
ghost expression indefinitely. Use an independent measure or helper that does
not call the owner. This conservative call-graph check applies before execution,
including when ghost execution is disabled. Reachable unresolved indirect
calls receive `E_UNSUPPORTED` because the checker cannot exclude owner re-entry.
