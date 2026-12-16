# Audit sweeps

Run `./oracle/sweep.sh reuse layout directory interfaces routes schema sdk provider`
with the lane compiler and the Cargo target directory set. Each command
uses one job by default and samples five faults with seed 1024. The
first stage builds just the relevant tests for Wasm, checks the named
exports and compares each answer. A survivor runs the full committed
replay. The ordinary check independently runs every case on native,
sanitizers, Pilot and Wasm.

The initial directory pass caught three faults. The two missed guards
were in the streaming path. The corrected run also checks the individual
error responses from the Rust walk. The earlier replay-only sweep of
the remaining implementation files is historical. See
`../steer-mutations.json` for its exact compiler pins and results.
