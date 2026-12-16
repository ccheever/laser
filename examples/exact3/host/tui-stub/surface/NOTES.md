## For the lead

The two rows remain in surface/coverage.csv. Keep the existing six
module order. No change to types.lsrk is requested. To enable direct
imports of the published rows in these six modules, copy
shared/{value_traversal,root_frame,surface_listener,text}.lsrk beside
types.lsrk **before** build_archive, focused_test, mutate and replay
in the parent scripts. Currently groups.joined copies these after
the first production build and the focused tests copy only types.
Until then the synchronous ABI carries traversal state in word loans.
