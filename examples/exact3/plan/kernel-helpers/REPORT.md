# plan-kernel-helpers

The port reached integrated rung 3 on all seven source files. Five
complete files account for 1,717 lines. Two partial files account for
1,366 lines. No files are exclusive to rung 1 or 2. None are assigned
rung 4. The total is 3,083 lines. There are nine inline tests and no
separate test files.

Compiler 2f0700f0 approved 3,678/6,315 Lean sites with 2,637 residual.
The 834 main comparisons, 3 audit comparisons and 6 private cases
passed on Native, ASan/UBSan, Pilot and Wasm. All 151 deterministic
mutations were refused. The automatic sample rejected 42 faults,
overlapping some deterministic seeds. No automatic candidates were
available for layout.lsrk. The earlier redundant guard is documented
in mutation-survivors.tsv. The combined Wasm certification initially
failed on the two-pass frame witness. Separate first and cached reads
passed the same assertions. The repository checks passed after fixing
the early malformed reference in the overlay script.

With compiler 2f0700f0 the nine unchanged helper tests and all 21
apple-stamp tests passed through the K library. The adapter matched
all 837 Rust vectors, including three supplemental comparisons.
The independent repository gate passed 22/22 caps regressions,
issue format and 1,637 references with zero errors or unchecked items.

The last mixed grant sample, 10,000 calls over nine paired trials, had
medians of 54.513 ms Rust and 142.023 ms K on a loaded machine. Heap
requests recorded through Rust's allocator were 1,860,000 and 0 bytes.
This measurement omits stack, native storage and RSS.

Two rows remain partial. The bridge and decoration style table still
require kernel StyleProps::set_dynamic and its typed patch and diagnostics.
The bridge also retains the kernel's thread scopes and table handles.
The paint subset lacks fully contextual platform, profiled, wide and
overridden colors. Motion parsing is K with default color links. Its
typed frame handles are Rust. Callback replay preserves order but can
take quadratic time. K bit helpers are callable at runtime only through
the adapter. See BLOCKERS.md and the crate's research.md for details.
