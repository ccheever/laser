# Porting an Exact3 crate to K

These rules bind every lane of the parallel port. The Rust reference is
Exact3 `fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f`. The K compiler is
`af0e038d40604495d1dd9d5f1d0fccee0baa4487`. Both are pinned per lane.
[LLP 0042](../../llp/0042-parallel-exact3-port.research.md) gives the
plan and its review. All ports are experimental. Shipping Rust stays.

## What counts

The goal is K that owns the work: state, allocation, algorithms, data
structures, failure and cleanup. A K entry point in front of a Rust
body is Rust. Progress is counted in Rust source files, each with a
status and the highest evidence rung it has passed.

| Status | Meaning |
|---|---|
| `complete` | Every item in the source file has a K counterpart that owns its logic and data. No handwritten Rust takes its place. |
| `partial` | K owns some of the file's behavior. The notes name what Rust or the host still owns. |
| `adapter` | Handwritten Rust that only forwards to K. |
| `untouched` | No K counterpart. |
| `replayed` | A Rust test file. It stays Rust and stays the oracle. Every case's inputs run against K. |

| Rung | Evidence |
|---|---|
| 1 | The K builds and verifies with Lean. |
| 2 | Differential: K equals the unmodified Rust crate on vectors, on all three K builds, and seeded mutations of the K are refused. |
| 3 | Integrated: the crate's unmodified Rust tests, and the tests of one real dependent, pass with the Rust bodies bypassed through a thin adapter over K. |
| 4 | An independent reviewer from another model family confirmed the row. Only the coordinator sets this. |

Claim less when unsure. Compiler generated bindings are build output.
The oracle harness and the adapter are scaffolding: list their line
counts in the README and never count them as ported.

## Where things go

A crate at Exact3 path `<dir>` is ported under `examples/exact3/<dir>/`.

- `*.lsrk`, at most 1,500 lines each. Mirror the Rust module split
  where it helps a reader find the counterpart. Keep every shared
  record and sum definition of the crate in one file.
- `coverage.csv`, one row for every Rust file of the crate at the pin:
  `rust_path,rust_lines,kind,status,rung,k_paths,notes`.
- `check.sh`: one command that rebuilds and reruns every check from a
  clean checkout and writes `evidence.json` with both pins, the host,
  and for each rung the commands run and their counts. A row's rung
  must follow from that file.
- `README.md`: what K owns, what Rust or the host still owns, each
  public Rust item with its K counterpart, and how to run `check.sh`.
- `oracle/`: the differential harness, its vectors and the adapter.
- `research.md`: findings for the port study: authoring friction,
  correctness results, ownership, weak evidence, misses and regressions.

Write only inside your own crate directories. Do not edit `crates/`,
`lean/`, `std/`, another lane's directory or the Exact3 reference.

## Proving a port

Work in this order and commit at each step.

1. **Differential first.** A Rust harness in `oracle/` links the
   unmodified crate. It harvests the inputs of every case in the
   crate's own tests and fixtures, adds boundary values and seeded
   random inputs, and records Rust's outputs, errors, counts and order
   as vectors. For a stateful owner the vectors carry progress,
   remaining credit, publication, refusal, cancellation and retry.
2. **K replays the vectors** under `laser test`, so the optimized
   build, the sanitizer build with forced checks and Pilot must agree
   with Rust and with each other.
3. **K tests only for what vectors cannot show:** private state, trap
   and refusal behavior, call order and misuse. Do not restate a Rust
   test whose inputs the vectors already carry.
4. **Mutations.** For each behavior claimed keep one seeded mutation of
   the K source that the checks refuse.
5. **Lean** (`--lean`). Record approved and residual sites. A result
   from `--tier1-only` is never reported.
6. **Integrated.** A thin adapter in `oracle/adapter/` presents the
   crate's Rust interface over the K library. Run the crate's
   unmodified Rust tests and one dependent's tests against it.
7. Build `--target=wasm32` as well where the Rust crate supports it,
   and run it where the machine can.

An independent audit reruns every claim, so a port must stand on its
own:

- **`check.sh` runs from any checkout.** It takes its tools and trees
  from the environment (`LASER`, `LASER_LEAN_CHECK`, the Rust tree in
  `RUST_TREE`, build output under `CARGO_TARGET_DIR` and
  `LASER_CACHE_DIR`) and names no lane and no absolute path.
- **K builds with no Rust source present.** A table or other generated
  data that the Rust keeps in a source file is committed as K. A build
  step that transcribes it from the Rust tree leaves that file
  `partial`.
- **Rung 3 calls K at run time** for every body a row claims. A value
  the adapter computes once at build time, from K or from Rust, stands
  in for K only where the Rust original is a constant.
- **Every failure branch and every boundary has a vector or test that
  refuses its mutation.** The auditor seeds mutations the lane did not,
  and each one the check accepts is a finding. `kmutate FILE.lsrk
  --root DIR --run 'COMMAND'` (on every lane's `PATH`) seeds one
  small fault at a time (a flipped comparison, a swapped operator, a
  constant one off) into a copy of the crate's K and lists the faults
  the command accepts. Run it on each implementation file with a
  command that tests the K and compares it with the committed vectors.
  A survivor gets a vector or test, or a line in
  `mutation-survivors.tsv` giving the reason the changed program is
  the same program.
- **A floating-point function Rust takes from the platform is ported
  as the `libm` crate computes it.** `f64::sin`, `hypot`, `powf` and the
  rest reach the platform's C library through `std`, and their last
  bit differs between macOS and Linux (47 of 60 functions on macOS
  arm64 against `libm` 0.2.16). K uses `examples/exact3/base/libm/`,
  which is bit-identical to the `libm` crate on every build. The
  differential compares K with Rust linked to the `libm` crate and
  must agree on every bit; against Rust with the platform library it
  records, per function and platform, how many inputs differ and by
  how many units in the last place, and a difference there is not a K
  defect. Where the Rust itself calls the `libm` crate, there is one
  comparison and it is exact.
- **The Rust reference is built with the toolchain it pins** (1.100.1
  in its `rust-toolchain.toml`). The environment selects it with
  `RUSTUP_TOOLCHAIN`, so a crate copied outside the tree builds with it
  too. Evidence records `rustc --version` and the compiler commit from
  the commands that ran, never as literals.

In this repository `@ref LLP NNNN` names one of Laser's own LLPs and
the repository check resolves it. Cite an Exact3 design in plain words
(`Exact3 LLP 1248 D4`) and never with `@ref`.

Timing is not part of a lane's gate. Give `check.sh bench` one named
workload that runs equivalent optimized Rust and K on the same inputs
and prints raw paired samples. Run it once to see it work. The
coordinator measures finished crates together on one machine.

## Shared code

A lane that needs a helper Rust gave for free writes it locally, names
it in `research.md` and reports it. The `base` lane publishes numbered
snapshots under `examples/exact3/base/`. Once a snapshot holds what you
need, copy those files unchanged into `vendor/base/` with the snapshot
number, and delete your local version.

A lane that needs an Exact3 crate with no K port yet ports the part it
uses into a local file and reports it. When that crate's own lane
publishes, vendor its files the same way.

## Crates that touch the host

Port by file. Take the files that need no host call first. They can
reach `complete`. Where the host surface is narrow (files, sockets,
time, threads), K owns the state machine: it issues explicit requests
and consumes completions, and a Rust shim only performs the operation.
Compare failure and cancellation traces with the Rust original. Where
a platform interface is the substance of the file, leave it `untouched`
and say so.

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
root current: status, the coverage totals by rung, what is next, what
blocks.
