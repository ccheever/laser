The entry closure contains a type or buffer lifetime outside fragment-v1.

Use booleans, supported integers, flat scalar value records/tuples and scalar
Options. Keep byte views and lists as borrowed parameters; do not copy, store,
return, rebind or own their descriptors. The lexer-v1 entry also needs its exact
published signature and Token/Refusal/Level/LexOut fields.

For example, replace a local owned list with an `inout xs: List<u8>` parameter
whose caller supplies initialized storage. Move allocation outside the closure.

[observed] The closed surface and scratch contract are in `showcase/FRAGMENT.md`
§§2, 4. Diagnostics include the source span, caller chain and a suggested rewrite.

Related: `E_FRAGMENT_EFFECT`, `E_FRAGMENT_CONSTRUCT`.
