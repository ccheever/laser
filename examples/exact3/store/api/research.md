# Byte-store interface study

[observed] K charges submissions before replacing a row. A 6-byte header makes
the sorted representation fit the very budget being checked, including
empty puts and deletes. Full discards the prefix. The EmptyStore validates
both bounds even for zero limit. Text formatting takes the validated
reason separately because a record cannot retain the loan.

The first key test failed in all three arms. Passing a named constant
to eq_at emitted an empty needle. Comparing a 13-byte prefix explicitly
fixed it. A let binding for the count also cleared a Lean cutpoint
failure on the direct cast. The first capacity mutant returned Full but
saved Busy. The test now inspects both. See lane BLOCKERS.md.

The compressed zero runs check logical charge and outcomes in Pilot.
The separate native and Wasm replays and the unmodified Rust tests
exercise complete 4 MiB buffers. The packed rows are also used in
store/memory. game/durable has a prefixed copy. sapi_utf8 is a local copy
of the numbered-file validator.

## Audit rerun

[Audit response](AUDIT-RESPONSE.md) lists the new failure cases and
ownership boundaries. The portable Lean counts below exclude the
separate native owner build. The timings measure the portable replay,
including observation. They do not measure the integrated Rust adapter
or establish performance for large stores.

## Checks

[observed] [Evidence](evidence.json) records 14 K tests with
2,146 commands in the frozen Rust trace. Optimized native,
ASan/UBSan with forced checks and Pilot agreed. The separate native
and Wasm runs each matched 2,146 debug and
2,146 release commands. Tests rejected 25 source mutations.
The Rust adapter runs passed 7 tests with 0 ignored.
These counts include dependent tests.

On compiler 3214567e Lean approved 169/327 sites on
each target, leaving 158 checked. The joined module includes the
trace entry and adapter ABI. Lean does not establish output equality.
The integrated build joins its private types with the ABI. No base
snapshot is vendored in this crate.

## Shared refusal v1

[observed] Three of the 14 tests also ran as an isolated sibling
import. Optimized native, ASan/UBSan, Pilot and Wasm passed all three.
Lean approved both sites in [shared/refusal.lsrk](shared/refusal.lsrk)
on native64 and wasm32. The portable refusal carries the same 13
status tags as SapiResult. It has no imports. See [EXPORTS.md](EXPORTS.md)
for reason ownership and numeric payloads.

A temporary consumer imported this module alongside the existing
sw_file_error from store/web/A/format.lsrk and its vendored constants.
The five file statuses mapped to kinds 13, 13, 6, 7 and 8. The test
checked the code and the resolved recovery and I/O messages on the
three K arms and Wasm. No web files or coverage rows changed.

## Third audit

[observed] The [audit response](AUDIT-RESPONSE.md) describes the
runtime call probes and seeded comparisons recorded under
`rungs.3.adapter` in the evidence. Earlier timing results below predate
these probes. The timing binary runs without instrumentation.

## One bench run before round 2

100 replays of 128 variable-size batches with replacement and deletion.
Three alternating pairs follow one warmup. Each process runs the same
release harness and checks its final digest against the other arm.
Elapsed time excludes process startup. Peak RSS includes it. The printed
range is the smallest and largest paired ratio on this shared arm64
machine. Use ./check.sh bench to repeat after ./check.sh.

Pair | Rust ms | K ms | Rust peak B | K peak B
---|---:|---:|---:|---:
1 | 12.0596 | 5.3994 | 2572288 | 2392064
2 | 9.3902 | 5.8625 | 2588672 | 2392064
3 | 11.8553 | 6.0428 | 2588672 | 2392064

1664 frames per replay. K/Rust median 0.510, range 0.448 to 0.624.

[inferred] Rust builds owned operations before insertion. K borrows the operands
and copies the winning rows. Small batches do not predict the cost of
moving a long sorted suffix. The sample is too small for a shipping decision.
