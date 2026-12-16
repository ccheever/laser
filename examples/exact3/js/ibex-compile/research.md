# Module compiler study

## App admission

The file has one inline escaped-quote test. The oracle reads that source
literal and invokes the unmodified crate, including for malformed escapes,
truncated numbers and multiple findings. The initial nine faults and a
scratch boundary test passed in Pilot, checked native and optimized native.
The borrowed K admission pass uses js/admit at 03cc742837 with base 007.
Plan and js/api types are unchanged. Local prelude.lsrk supplies the missing
js/prelude filter over refused findings. It ignores unrelated refusals,
bridges and guarded probes. App admission has no persistent allocations.
The shared types use private nested records, so oracle/join.py joins a fixed
order with indentation expanded only in scratch.

A cold Cargo test compiled the unmodified crate offline. A first attempt
to link the oracle by library name failed with E0463. Multiple versions
of a dependency need all of Cargo's search directories retained.
This first comparison does not yet measure timing or cover accepted source.

## Bundle, resolver and compact integer modules

K compares endpoints before narrowing. An ASCII prefix and suffix force
valid UTF-8 boundaries once the entire source has passed admission.
The local prelude and the emitter share base 007. Rust Debug spelling
uses the vendored kernel/style string writer with num's byte primitives.
The remaining style append operation delegates to num_bytes locally.

A first pass at the K atom directory failed module vectors 86, 87, 90
and 91 on every arm. The resolver reserves sorted property atoms and
the compact layout promotes three hot Promise atoms. Relocating the
instruction operands by the export's actual position fixed the four
differences. The added duplicate-Promise rejection then failed on all
three arms. Both copies were substrings of the same diagnostic, so the
duplicate check must run before substring packing. The corrected replay
passed 124 tests, with 118 reference cases. The generated native driver
matched 1,000,000 batches including 1,000 integer modules. Most batches
exercise early failures. Timing is recorded separately by check.sh bench.

The first integration run used the external compiler for successful
compilation. The original inline test passed. Of the exact-js-ibex tests,
164 passed, one was ignored and slab_wire failed to start Bun. Record the
failure even when a different dependent exercises the port.
