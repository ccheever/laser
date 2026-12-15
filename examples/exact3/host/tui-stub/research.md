# TUI lead study

## Generation history

The oracle reuses reload_integration staging IDs and distinguishes duplicate
generations by immutable IBC contents. It also drives capacity 0, 1, 2,
3 and 8, wrapping, eviction and repeated empty pops. K selects the visible,
overwritten and retired slots. The adapter lends the three words and holds
the reference-counted artifacts. Rust still owns the Arc implementation
and allocation of the slot backing store. Neither example tree needed to
be copied. The design follows the reservation and release discipline of
directory and layout_graph with a dense circular array.

Primary baseline before measuring is 200,000 pushes, one current view per
push and one rollback every fourth push at capacity eight. Both versions
clone the same sized Arc payloads and checksum the same results. Compile
the reference package and driver with opt-level 3 and K with --release.
Measure nine triples of warmed wall time, rotating arm order and using
a second stock run as a noise control. Record child peak RSS with wait4,
including startup. Compare medians and the paired range. The cost includes
the native call boundary. Neither memory nor timing isolates the compiler,
and the session workload remains unmeasured.

The initial isolated ring replay passed six tests on the three arms and
Wasm. The 40-condition kmutate sample refused 39. The equivalent clamp
is in mutation-survivors.tsv. The linked oracle remains the gate for
the committed results. All outputs live under the supplied target and
cache directories. The Rust checkout lacks git metadata, so Exact3
identity comes from EXACT3_PIN. K_PIN and rustc --version are recorded
at run time.

The linked unmodified package supplied 250 matching operations. The
six tests passed all three arms and Wasm, and both deliberate mutations
failed. Lean approved 10 of 21 production sites. Checks stay live on
the other 11.
