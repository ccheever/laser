# Pilot: properties run in main's task and world under --ghost instead of an isolated test world

**Status:** Closed
**Resolution:** Run properties reuse the isolated test runner, each with a fresh world/task/heap; failures retain evidence and allow later properties and main to run. Allocation and main-output fixture pins isolation; native ghost execution refuses with E_UNSUPPORTED.
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-24

[observed] `run --ghost` previously ran every property in main's root task,
so one assertion aborted main and properties shared its heap. Properties now
reuse the isolated test runner, each with a fresh world and task. The fixture
`tests/conformance/specification/property_isolation.lsr` allocates and fails
in two properties, then prints from main. The regression checks independent
allocation IDs, test-world domains, both failures, and main's output. Native
ghost execution explicitly refuses with `E_UNSUPPORTED`.
