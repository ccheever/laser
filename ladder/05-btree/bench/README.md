# Benchmark

`input.ops` (about 500,000 operations, 10 MB) and `golden.out` (10 MB) are
generated, not committed: `python3 tools/gen_fixtures.py` from the rung
directory regenerates them deterministically (seed 5) together with the
fixtures; it takes about 18 minutes in the Python oracle.
