# Native refuses const items used as values (T4 author turned 52 constants into functions)

**Status:** Closed
**Resolution:** P61 inlines immutable literal, tuple, record, variant and dependent constants in both emitters, with named refusal for cached object identity; native lockstep fixtures and main reachability.
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-24

<what is wrong, where, and how to reproduce it>
