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

## Second merge at a4758abd

Lex and cursor joined from 19 sources. Both native64 and wasm32 built
without the Rust tree, with 780 of 1,535 sites approved. No other group
or shared request had landed. The full check is queued behind the first
corpus sweep. The independent cursor run passed 168 integrated tests.

## Third merge at e1c90be60

The coordinator branch now includes GROUPS.tsv. No new syntax group
or type request had landed. The 20 production files for lex and cursor
built on both targets with 951 of 1,805 sites certified. Update 2
rejects unresolved K calls. The root join also checks cs_ calls before
invoking the compiler. See PLAN.md for block, refusal and use APIs.
