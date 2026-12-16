# Audit sweeps

The subsequent shared-loan run is documented in ../seam-samples/README.md.
The manifest for this earlier audit is previous.json.

Run `./oracle/sweep.sh reuse layout directory interfaces routes schema sdk provider requested`
with the lane compiler and Cargo target directory set. Run only the affected
files after changes. Each file uses five faults with seed 1024 and one
job by default. The fast command joins the implementation and replays
the relevant assertions on Wasm. The full command reruns the committed
native replay on a survivor. The ordinary check independently runs all
cases on native, sanitizers, Pilot and Wasm.

The first directory sample missed the child containment and error
operation checks. The first SDK and provider samples missed an exact
buffer fit. Files ending in -initial.tsv preserve these findings.
The affected files passed a second sample with the added checks.
The remaining two schema mutations are equivalent. See
`../../mutation-survivors.tsv`.

`inputs.json` keeps the initial input hashes and changes made for the
directory retest and the final three files. The original run progressed
file by file while directory tests were being added. The hashes identify
the revisions of those tests. They do not imply that every sample ran
on the final joined graph. The directory-only changes do not alter the
other files' selected cases. The separate requested module was added
after the first pass. The ordinary check verifies the current tree and
recorded sample digests against `../audit-samples.json`. To record a
new sample copy its TSV from `$CARGO_TARGET_DIR/packages-mutations`,
review every survivor, preserve its inputs here, and run
`python3 -B oracle/samples.py` from the group root.

The old `../steer-mutations.json` keeps the previous pins and outcomes
on unchanged implementations. Only their source hashes are checked.
Unchanged historical samples do not add to this run's counts.
