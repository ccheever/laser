# Native does not lower bytes.get (T4 author worked around with a List<u8> table)

**Status:** Closed
**Resolution:** P61 lowers bytes.get to Option<u8> in C and Rust, retaining operand snapshots and returning None outside bounds; native lockstep fixture.
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-24

<what is wrong, where, and how to reproduce it>
