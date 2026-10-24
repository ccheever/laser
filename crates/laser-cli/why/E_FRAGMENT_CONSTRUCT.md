The entry closure uses a construct outside the closed fragment surface.

Use initialized scalar locals, flat records, indexing, direct calls, if/match,
bounded while loops and half-open integer ranges. Replace `loop { ... }` with
an explicitly ranked `while`; replace owned collections with caller buffers.
Contracts, closures, resources, regions, Laser template expressions and unsafe
code stay outside.

[observed] `showcase/FRAGMENT.md` §§2, 4 list the admitted constructs and named
elaborations. Extraction refuses the whole specification on any failure.

Related: `E_FRAGMENT_TYPE`, `E_FRAGMENT_BOUND`.
