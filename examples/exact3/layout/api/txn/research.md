# Transaction experiment

[observed] The paragraph-limit fixture from incremental/rollback.rs keeps
the parent epoch unchanged. Varying the number of writes exposes a charge
boundary at 31 distinct field edits plus one dirty key. Completion needs a
separate drain operation. The first slice compares remaining budget, spent,
visible value and result on every poll including zero credit. It uses a
prior-limit stack fixture. It does not exercise tree snapshots yet.

[observed] The local Apple SDK's TAPI stubs reject the installed LLD.
The check selects the system linker for native tests. Direct rustc consumers
of Cargo's LLVM 23 bitcode failed on the system linker, so the oracle builds
release dependencies with LTO off. Neither change removes sanitizer checks.
