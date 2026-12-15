# Contract syntax integration

Use the frozen shared.lsrk and the parser call signatures in PLAN.md.
Declare production source order in your directory's sources.txt, one
relative path per line, excluding tests, bindings, shared.lsrk, and
vendored helpers already in the root. Keep private tests under oracle/
or in tests.lsrk. The aggregate build includes snapshot 002 text and
number once. The signed argument to base_digits is named is_signed.
Set RUST_TREE to the pinned reference for group checks. K compilation
alone must succeed without it. Keep changes and group checks in the
assigned directory. Put shared requests under “For the lead” in NOTES.md.

## First merge at 4c2a6677

Only lex had landed. The joined native64 and wasm32 builds passed.
No shared requests were pending. The cursor owner also writes the CST.
The parse_cases owner covers all Slate test cases.
