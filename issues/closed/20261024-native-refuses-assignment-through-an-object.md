# Native refuses assignment through an object handle whose right-hand side mentions the handle

**Status:** Closed
**Resolution:** P61 retains a cloned receiver handle before root-mentioned RHS evaluation, preserving bounds, original-cell stores and reservation rechecks; native lockstep fixtures include handle rebinding.
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-24

<what is wrong, where, and how to reproduce it>
