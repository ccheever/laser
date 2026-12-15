# Porting an Exact3 crate to K

These rules bind every lane of the parallel port. The Rust reference is
Exact3 `fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f`. The K compiler is
`af0e038d40604495d1dd9d5f1d0fccee0baa4487`. Both are pinned per lane.
[LLP 0041](../../llp/0041-before-parallel-ports.research.md) gives the
reasons. All ports are experimental. Shipping Rust stays in place.

## What counts

The goal is K that owns the work: state, allocation, algorithms, data
structures, failure and cleanup. A K entry point in front of a Rust
body is Rust. Each Rust file of a crate has one status in the crate's
`coverage.csv`.

| Status | Meaning |
|---|---|
| `complete` | Every item in the file has a K counterpart that owns its logic and data. Its tests run in K or a differential test covers them. No handwritten Rust takes its place. |
| `partial` | K owns some of the file's behavior. The notes column names what Rust still owns. |
| `adapter` | Handwritten Rust that only forwards to K. |
| `untouched` | No K counterpart. |

A crate is complete only when every one of its files is. Compiler
generated bindings are build output and count as neither. An oracle
harness in Rust is test scaffolding. List it in the crate README and
keep it out of the coverage claim. Claim less when unsure. An
independent reviewer rechecks every `complete` row against the source.

## Where things go

A crate at Exact3 path `<dir>` is ported under `examples/exact3/<dir>/`.

- `*.lsrk`, at most 1,500 lines each. Mirror the Rust module split
  where it helps a reader find the counterpart.
- `coverage.csv` with one row for every Rust file of the crate at the
  pin: `rust_path,rust_lines,status,k_paths,evidence,notes`.
- `README.md` with what K owns, what Rust or the host still owns, the
  K interface with its Rust counterpart, and Bash commands that rebuild
  and rerun every check from a clean copy.
- `oracle/` for the differential harness and its inputs.
- `research.md` with findings for the port study: authoring friction,
  correctness results, raw timings and memory against equivalent
  optimized Rust, ownership, weak evidence, misses and regressions.

Write only inside your own crate directory. Do not edit `crates/`,
`lean/`, `std/`, another lane's directory or the Exact3 reference. If
you need a shared helper, write it locally, name it in `research.md`
and report it. One lane owns `examples/exact3/base/` and consolidates.

## Correctness before speed

1. Port the crate's own Rust tests to K tests, case for case. Run them
   with `laser test` so the optimized build, the sanitizer build with
   forced checks and Pilot agree.
2. Build a differential test against the unmodified Rust crate on
   matched inputs: the crate's fixtures, boundary values and seeded
   random inputs. Compare every output, error, count and order. For a
   stateful owner compare progress, remaining credit, publication,
   refusal, cancellation and retry after failure.
3. For each behavior claimed, keep one seeded mutation of the K source
   that the tests refuse. A test that has never failed proves little.
4. Verify with Lean (`--lean`). Record approved and residual sites.
   Never pass `--tier1-only` in a result you report.
5. Build `--target=native64` and `--target=wasm32` where the Rust crate
   supports both, and run both.

Then record one timing and memory baseline against equivalent
optimized Rust on a named workload, with raw paired samples. Do not
tune. Move on even when K is slower. Say so in `research.md`.

## Interfaces

- Keep portable data fixed width. Indices and lengths are `u32`. Byte
  counts are `u64`. Use `usize` only in standalone code whose meaning
  depends on the machine ([LLP 0041.004](../../llp/0041.004-target-sized-integers.rfc.md)).
- Text is UTF-8 in `Slice[u8]`. Validate at the boundary that accepts it.
- Report expected failure as a value: a sum or a status with progress
  and remaining capacity. A trap means the call's unpublished work is
  discarded and its charge is unknown.
- One owner publishes, charges and releases each piece of state. Name
  it in the README. Keep record types opaque where a private invariant
  matters, with checked constructors.
- Functions may cross K files with scalars and slices today. A record
  type cannot. Until [record imports](../../llp/0040.001.000-native-record-imports.rfc.md)
  land, a crate that shares a record across files joins its sources in
  a fixed build order, as `examples/game` does. Prefix every top-level
  name with the crate's short name so joined crates cannot collide.
- Floating point uses round to nearest even with gradual underflow.
  Build C with `-ffp-contract=off`. Keep raw `u32` or `u64` payloads in
  codecs, because float bit conversions canonicalize NaNs.

## When K cannot say it

Stop and report before working around a missing capability with Rust.
Add a section to `BLOCKERS.md` in your lane root with the smallest K
file that shows the limit, the compiler's exact output, the Rust it
came from, the capability you want and what you did instead. The
compiler has its own owner. A lane never changes it.

## Checkpoints

Commit to your lane branch after each coherent step with a message
that says what K now owns. Do not push. Keep `REPORT.md` in your lane
root current: status, the coverage totals, what is next, what blocks.
