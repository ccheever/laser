# Hosted game audit response

The independent review confirmed all nine coverage rows at rung 3. It found
no Rust fallback or differing answer in the version it tested. This response
addresses its six findings. [Evidence](evidence.json) records the current
compiler and Rust toolchain, commands and measured counts. The original
Rust files stay unchanged.

## F1. Stale shared code and strict pins

The six files listed in the stale inventory were refreshed with the base
refresh tool. All nine base dependencies match snapshot 006. The GPU
manifest hash module now matches its current source too. Every check mode
runs the repository's read-only snapshot check from a checkout-relative
path. It reports each file's matching versions and rejects missing, edited
or stale dependencies. In disposable copies, replacing codec with 005 and
adding one newline to that copy each failed before K compilation.

Base 006 permits a plus at the beginning of a hexadecimal byte. The hosted
Rust decoder accepts only hex digits after trimming. With the refreshed
codec, the new `test_hw_strict_pin` failed on all three arms before the
hosted guard was added. The guard runs after the 64-byte length check.
The K test puts a plus at every position. Three public Rust vectors cover
the first and last byte and surrounding whitespace. The native generator
also compares trimming around a valid digest for every Unicode scalar.
A directed fault removes the guard.

## F2. Pending haptics on restore (M02)

`test_hw_restore_haptics` starts with three pending cues. An invalid focus
tag preserves the queue. The valid 43-byte envelope reaches completion
with zero cues. The native differential checks a truncated and a complete
simulation save against the private Rust loader and drains both queues.
The directed M02 fault replaces the clear with a self-assignment.

## F3. Control escaping and the record limit (M10)

`test_hw_control_limit` checks the charges for bytes 0x1f and 0x20. The
test builds a canonical string of 10,922 copies of 0x1f with a two-byte
or three-byte suffix. The first emits exactly 65,536 bytes, including the
expected escapes and quotes. The second refuses before writing the opening
quote. Both run against the private Rust encoder too. The directed M10
fault lowers the length cutoff by one.

## F4. Same-length publication changes (M12)

`test_hw_equal_size_update` publishes 1, repeats 1 at a different offset,
then submits 2. It checks the retained span, byte cost, dirty state,
sequence and serialized object. The native comparison follows the update
sequence 1, 1, 2, 2, 1 against Rust's private accept and snapshot methods.
The M12 fault drops the equal-length content comparison.

## F5. Dynamic byte comparisons

The envelope compares its magic with a byte literal. The joined program
links a local `gh_eq` that uses the shared byte comparison loop. The join
omits the host helper with the parameter needle, leaving the vendored
source byte-identical. The test prefix helper uses that same loop.
The envelope replay flips every magic byte. Origin, digest and publication
comparisons exercise equal and unequal dynamic slices.

## F6. SDK discovery and reverse declarations

The SDK lookup consumes the complete receipt list even after finding the
first SDK, so the producer never writes to an early-closed pipe. The
standalone publication suite passed from Python with SIGPIPE ignored and
both SDK overrides unset. The Darwin branch changes only the linker SDK.

Field construction appends fixed-width rows. A single in-place K heapsort
orders them by key and declaration id, followed by a linear pass that
combines duplicate flags and keeps the last formed schema. This takes
O(n log n) key comparisons and constant auxiliary sorting space.
`test_hw_field_index` covers reverse order, empty and prefix keys, absent
keys, duplicates and both orders of a formed/formless collision. The
native check builds 1,000 and 5,000 descending declarations and verifies
every lookup and id. It records timing samples in `grammar.log.stderr`.
After one warmup the median of 12 measurements was 0.258 ms at 1,000
and 1.492 ms at 5,000. Increasing the field count fivefold increased
median construction time by a factor of 5.78. Timings include construction of the key buffer, K calls and
the in-place sort. Elapsed time on a shared machine is diagnostic only.

## Mutation results

The required survey used seed 731 and 40 mutations per implementation
file. Tests refused 278 of 280 changes. The two equivalent comparisons
concerned an empty remainder at a section boundary and the nonzero
length of a successfully printed number. All 40 publication mutations
were refused. The independent M02, M10 and M12 changes are also
permanent directed faults in the full check.

### Additional mutation sample

Alongside the sample in `check.sh`, the following command ran once per
implementation file in a copy of the same source. The command inside
each copy joins its own K and replays the committed vectors. The
original tree only identifies which declarations changed for test
selection.

```sh
for file in *.lsrk; do
    HW_SOURCE="$PWD" kmutate "$file" --root . --run "./oracle/fault.sh $file" \
        --max 20 --jobs 1 --seed 61215 --timeout 100
done
```

The final repeat rejected 137 of 140 samples. Three equivalent changes
were elapsed time at equal timestamps, saturating addition at exact
capacity and the sign check on a successful end offset. All three are
listed in [the exceptions](mutation-survivors.tsv). None timed out.
Earlier samples led to explicit tests for presentation flags, retry and
withdrawal, key charging, destination capacity, object opening and empty
names. Both binary searches now have a bound of 32 probes, enough to
halve any u32 range. The directed tests also perturb both stop conditions.

## Verified archive

The standalone and full runs used a fresh Git archive of
`a17df541fcb60c6eec3f0688fe033ba43f4b2f80`. Both Rust tree variables
were unset in the standalone run. All 75 files retained identical
SHA-256 digests and modification times. Only documentation and the
recorded evidence changed afterward. The macOS arm64 run passed 253
three-arm tests, 239 compact rows, 47 distinct original hosted tests
and 19 dependent tests. All 52 individually skipped native bindings
failed their selected tests. All 40 directed faults failed a named
test, including M02, M10 and M12. Linux x86-64 was unavailable here.

## Reproduction

Run `./check.sh k` without a Rust tree, then `./check.sh` with the pinned
Rust tree in RUST_TREE. The [README](README.md) describes the remaining
environment. The full run checks Rust vectors, traces, original test files,
dependent tests, individual runtime bypasses, generated comparisons and
mutations. The [mutation exceptions](mutation-survivors.tsv) give the
invariant for each equivalent change. The reference excludes wasm32.
