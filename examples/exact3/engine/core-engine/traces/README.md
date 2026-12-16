# Generated engine turns

Run `./check.sh` here with the lane environment. Cargo selects the
fuzz_tests library module, including the four ignored probes. The
runner clears EXACT_FUZZ_* overrides so the generator uses its
original seed, counts, variants and shrinking rules. It requires the
full roster parsed from the assigned sources in all runs.

All twelve files are fixtures, tests or test-only helpers. The ten
nested modules retain the census kind src. Their only entry point
is the test-only mod fuzz_tests in src/lib.rs. The action queue
source and compiler fixture enters via fuzz_tests/actions.rs. No
generator, oracle or expected result becomes production K.

The stock run checks the original tests. A second scratch run taps
post and take_revision, preserving the original decisions and test
bodies. Each turn records the ordered requests that actually ran.
The K tests replay these inputs through ce_post_step and
ce_engine_revision. The final Cargo run replaces both Rust decision
bodies with the existing engine adapter over the compiled K routines.
All provider operations, including the underlying projection, stay
in Rust for this comparison. See [research.md](research.md) for the
limits of this replay.
