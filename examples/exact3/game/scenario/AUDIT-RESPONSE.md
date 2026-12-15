# Response to the independent scenario audit

The audit refuted the previous submission (57ddbe47c, Linux x86-64).
I marked drive, run/observe, sweep and why partial while repairing the
findings. The checks below run on the merged compiler 2f0700f0. The
coordinator decides the follow-up audit and rung 4.

## F1. Observation values and viewport

The old adapter converted values to strings and recomputed viewport
dimensions. In [the observation code](run/observe.lsrk), sc_observe_value
now renders integer and view IDs, float bits through base_display, booleans
and both Entity words. sc_target renders LookTarget. sc_look publishes
viewport width and height with the rectangle, safe area, size and verdict.
The adapter passes typed bits, borrows existing strings and uses those
returned dimensions. Render records, user predicate text and the external
engine's first-difference description still come from their owners.

The default check compares 4,105 float fields directly with Rust Display,
including both zeros, a subnormal, infinities and NaN. test_sc_audit_fields
checks the other forms and invalid values. The geometry and report vectors
compare the assembled answer. The viewport and boolean substitutions in
[the mutation list](oracle/mutations.tsv) must fail a named test.

## F2. Three surviving substitutions

I ran the new [regressions](oracle/regressions.lsrk) first. The two
unmodified tests passed. The independent substitutions gave these failures.

| Mutation | Input and expected result | Observed with fault |
|---|---|---|
| M1, omit right NaN guard | Union [10,10,20,20] with a rectangle whose right side is NaN. Right stays 20. Also check the left side. | FAIL test_sc_audit_rect |
| M3, zero on saturation | Left inset 1e10 at scale 1 must saturate to 2^32 as f32. Test the threshold and preceding float too. | FAIL test_sc_audit_rect |
| M6, checked tick addition | Start at u64::MAX. Release (tag 1) wraps to zero. Press (tag 0) also emits its release. | FAIL test_sc_audit_press, integer overflow at 18446744073709551616 |

The default check reapplies all three substitutions. A mutant must compile
and fail in its test family. The Lean check also rejects increases over
the recorded residual count for the same compiler pin.

The signed-zero note led to a separate failing test on this arm64 host.
Runtime Rust with black_box selected negative zero for min and positive
zero for max. sc_edge uses the target fact for that rule and preserves
the second operand on x86-64 as observed by the reviewer. test_sc_audit_zero
exercises both rules. The new run here covers macOS arm64.

## F3. Generated parser comparisons

[The generator](oracle/generated.rs) uses seed 0x5eed231100abcdef. Each
drive goes to stock data::decode and both K paths (contiguous and windowed).
Compare full re-encodings on success and error strings including offsets on
refusal. The K side uses sc_emit. No adapter derive encodes or decodes the
Drive envelope. The core InputEvent codec remains a dependency. The
generator composes nested events, arbitrary tags, bad counts, truncations,
trailing data, control bytes and invalid UTF-8. It also runs History::named
and drive_command against K, including non-Unicode OS arguments. Assertions
include the input and iteration. The default check records the measured
counts in [evidence.json](evidence.json).

| Entry | Success or recognized mode | Refusal or usage |
|---|---:|---:|
| Drive, same inputs through both decoders | 336,790 | 663,210 |
| History | 144,138 | 855,862 |
| Command | 205,545 | 794,455 |

Recognized modes include valid syntax followed by file or scenario errors.
The comparison includes those errors.

## F4. Skipping K

[The native gate](oracle/adapter/bypass.py) requires the committed binding
set to return at runtime. Passing stock-only Rust fails that gate. For
each observed entry a separate run omits K and returns Fail(9709). Require
the bypass marker, propagated error, failed process and no return for that
entry. A test that catches any panic originally accepted this fault. It
still runs in the main suite. Other callers witness its bindings. CLI
runs apply the same check. A separate [generated C control](oracle/paths.py)
requires replay to fail on an early return in each of the 141 scenario
bodies, including private helpers. The Wasm comparison checks pins and the
refusal text against the original example, then requires a skipped counter
increment to change the pins.

## F5. Widths and refusal fidelity

* sc_decode_window keeps absolute u64 positions and borrows up to 28
  bytes of the wire header at a time. sc_emit writes header, input and
  pin sections in packets. Individual encoded counts retain Rust's u32
  limit and panic text. Separate pin columns avoid a doubled loan length.
* sc_plan uses a u64 input cursor. Rollbacks lend up to 16,384 offsets
  at a time and advance the base tick on the last chunk. Only Wait returns
  0xfffffffe. Invalid tags, overflow and invalid loans use a distinct
  internal failure. Previously they all reported a portable wait.
* sc_worker, sc_capture and sc_fold operate on wide indices and steps.
  sc_merge_rank directs a stable merge by total error and original u64
  candidate index. Rust supplies the two index buffers, workers, engine
  callbacks and row reads.

test_sc_limits_large_cursor failed on the previous 32-bit limit. The
limits tests now check adjacent sizes, maximum encoded counts, an offset
beyond 4 GiB with exact diagnostic text, stride and rank ties, and distinct
wait and misuse results. These use continuation states and small loans.
They do not require a physical multi-gigabyte allocation. Ordinary data
also flows through the full adapter and the stock trace, ranking and
drive comparisons.

## Verification

The clean default run rejected 92 individual native bypasses, the Rust
fallback, 17 CLI bypasses and the Wasm no-op. All 40 manual controls
passed. All 173 substitutions failed a named test. Across 17 files, kmutate refused 612 of 627 changes with zero timeouts.
[The remaining 15 changes](mutation-survivors.tsv) are equivalent.
After adding tests I repeated the changed drive join and checked the
combined [sweep evidence](mutation-evidence.json) with a 118-test control.

## Scope and remaining costs

The original public Data traits are still available to external Rust
callers. The overlay replaces Drive::encode and both scenario decode
sites. It leaves the core event and caller-defined argument schemas in
their defining crates. Rust owns physical loans and engine effects. The
feedback lookup and report scans can still take quadratic time in the
number of distinct causes or rows. This is a performance limitation
compared with the reference BTreeMap. The four partial source rows and
the untouched facade remain listed in [coverage.csv](coverage.csv).
