A call is indirect, recursive, unlisted, or overlaps a reserved mutable root.

Use direct monomorphic functions in an acyclic call graph. Pass each complete
inout root once, with shared buffer borrows disjoint from mutable roots. Take
scalar snapshots before the inout argument: `f(x + 1, x)` can be admissible
when the second parameter is inout; a later read of reserved `x` cannot.

Replace recursion with a bounded loop and unlisted builtins with admitted
scalar operations or indexing. Distinct fields of one root do not establish
disjoint mutable borrows.

[observed] `showcase/FRAGMENT.md` §2 defines call ordering and alias restrictions.

Related: `E_FRAGMENT_EFFECT`, `E_FRAGMENT_BOUND`.
