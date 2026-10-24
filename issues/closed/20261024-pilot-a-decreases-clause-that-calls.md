# Pilot: a decreases clause that calls its own function recurses until stack overflow instead of failing the descent check

**Status:** Closed
**Resolution:** Checker rejects direct/transitive owner re-entry from specification and ghost calls with E_SPEC_RECURSION; seven conformance fixtures pin the diagnostic before every executor.
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-24

[observed] Clause evaluation could re-enter its owning function before establishing
its measure and overflow the host stack. The checker now walks call edges from
each specification/ghost call and rejects a path back to the owner at the call
span. Direct and transitive decreases, invariant, and ghost fixtures are
`tests/conformance/specification/{decreases,invariant,ghost}_owner_{direct,indirect}.lsr`.
The callback fixture `decreases_owner_callback.lsr` also covers a helper
invoking the owner indirectly; unresolved callback targets receive an explicit
`E_UNSUPPORTED` refusal. All three executor commands reject these inputs before runtime with
`E_SPEC_RECURSION`.
