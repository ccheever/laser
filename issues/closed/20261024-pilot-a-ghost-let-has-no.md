# Pilot: a ghost let has no frame slot under --ghost (lookup can panic or collide with the next local)

**Status:** Closed
**Resolution:** Ghost-enabled Pilot programs allocate distinct ghost frame slots; erased programs reserve none. Property ghost/runtime-let and layout regressions pin both modes.
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-24

[observed] Pilot's erased frame layout omitted ghost bindings even with ghost
execution enabled. Ghost-enabled programs now build layouts and lexical facts
including those bindings; default programs keep them absent. The fixture
`tests/conformance/specification/ghost_property_slots.lsr` reads a ghost let
after a runtime let. A layout regression verifies distinct enabled slots and
no erased ghost slots. Native ghost execution explicitly refuses with
`E_UNSUPPORTED`.
