# Formatter drops ordinary source comments

**Status:** Closed
**Resolution:** Preserve ordinary source-comment trivia in the printer, with idempotent printer and CLI regressions.
**Systems:** Compiler
**Author:** Codex
**Date:** 2026-10-23

`laser fmt repro_fmt.lsr` deletes the leading module comment, the sign restoration
explanation inside `decode`, and the trailing comment on its final expression.
Ordinary comments are discarded by lexing and have no AST representation.
The regression fixture is `tests/conformance/lexical/repro_fmt.lsr`.
