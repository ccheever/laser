## For the lead

The two rows remain in surface/coverage.csv. Keep the existing six
module order. No change to types.lsrk is requested. To enable direct
imports of the published rows in these six modules, copy
shared/{value_traversal,root_frame,surface_listener,text}.lsrk beside
types.lsrk **before** build_archive, focused_test, mutate and replay
in the parent scripts. Currently groups.joined copies these after
the first production build and the focused tests copy only types.
Until then the synchronous ABI carries traversal state in word loans.

The parent vendor comparison now fails for host/terminal/image.lsrk
and surface.lsrk. The group check carries the current copies in
surface/vendor, plus host/terminal/shared.lsrk and base/table.lsrk.
To refresh the lead build include table before the terminal sources,
combine their imports at the top and copy shared.lsrk beside types.lsrk
in all scratch builds. The new image and surface functions take TermKey
slices. Existing frame parsing and validation are unchanged.

For Plan mismatch diagnostics the next joint dependency set needs
plan/values/format.lsrk, its exact-num formatting dependencies and
Unicode helpers available in both the production and focused joins.
The adapter currently rebuilds a Plan value only on that error path.
The runtime audit observed all 16 K exports through the harness.
The default tests exercised 15, with tui_surface_mount reached by
the separate VM harness only.
