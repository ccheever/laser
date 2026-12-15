# LLP 0042 — Running the Exact3 port in parallel

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Compiler, Interop, Verification
**Author:** Claude Fable 5.2, coordinating
**Date:** 2026-12-14
**Related:** [The port](0040-exact3-port.research.md), [the game workspace](0040.001-game-workspace.research.md), [before parallel ports](0041-before-parallel-ports.research.md), [the lane rules](../examples/exact3/PORTING.md)

## Scope

[confirmed] On 2026-12-14 Charlie Cheever asked for as much of the
Exact3 Rust codebase as possible to be ported to Laser K by 21:00
Pacific on Wednesday 16 December, by many agents at once, with Astra
6.3 writing the code and one coordinator integrating. Correctness and
ownership come first. A wrapper around a Rust body earns nothing.
[The replacement rule](../AGENTS.md#reassess-each-laser-k-port) stands.

[observed] The reference is Exact3 `fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f`,
main at 23:09 Pacific on 14 December. It is 169 commits after the pin
of [LLP 0040](0040-exact3-port.research.md#scope) and differs from it
in 337 Rust files. The compiler is
`af0e038d40604495d1dd9d5f1d0fccee0baa4487` and no lane changes it.
The work is on branch `port/exact3`.

## What there is to port

[observed] The pin has 7,323 Rust files with 2,802,789 physical lines
in 309 crates over three Cargo workspaces. Dropping blank lines and
lines that start with `//` leaves 2,511,456. Of those, 1,184,241 are
source and 1,276,662 are tests. The rest are build scripts, examples
and fixtures. The crates use 138 external crates directly.

| Subsystem | Crates | Files | Lines | Source | Tests |
|---|---:|---:|---:|---:|---:|
| game | 90 | 2,086 | 601,463 | 184,229 | 310,710 |
| contract | 8 | 737 | 321,294 | 179,566 | 102,551 |
| engine | 30 | 727 | 301,173 | 132,099 | 137,409 |
| store | 14 | 443 | 183,211 | 46,622 | 114,637 |
| apple | 14 | 417 | 177,950 | 54,244 | 107,162 |
| web | 3 | 360 | 159,907 | 72,647 | 77,584 |
| layout | 10 | 369 | 154,716 | 83,593 | 58,761 |
| gpu | 12 | 316 | 113,282 | 44,656 | 56,593 |
| session | 11 | 220 | 88,137 | 33,601 | 47,194 |
| android | 5 | 166 | 73,850 | 24,062 | 42,323 |
| 43 others | 112 | 1,482 | 627,806 | 328,922 | 221,738 |

[observed] The dependency graph over workspace crates is 14 levels
deep. Forty crates depend on no other workspace crate. `game/core` has
69 dependents, `plan` 61, `engine/api` 46, `gpu/device` 34 and `scene` 33.

## What K can own today

[inferred] A text scan sorts each crate by the hardest thing it asks
of K. The scan counts words such as `unsafe`, `extern "C"`, `async`,
`dyn` and `std::fs`, so the shares are estimates. One crate holds the
whole of its line count in one row.

| Kind | Crates | Lines | Share | What K needs |
|---|---:|---:|---:|---|
| Self-contained | 57 | 138,970 | 5.0% | Nothing new. Scalars, slices, records, sums, arenas and pools. |
| Shared types at scale | 138 | 539,847 | 19.3% | A record or sum type used across files and crates. Text, maps and growable storage as a library. |
| Polymorphism or async | 26 | 505,720 | 18.0% | Traits, closures and generics restated as closed sums and explicit calls. Async restated as a resumable owner, as the [flex trial](0040-exact3-port.research.md#flex-distribution) did. |
| Host boundary | 87 | 1,616,970 | 57.7% | A way for K to call the operating system and platform libraries: files, sockets, threads, processes, Metal, Vulkan, JNI, AppKit, SQLite, TLS. |
| Serves Rust only | 1 | 1,282 | 0.0% | A derive macro. It goes when its dependents go, or becomes generated K source. |

[observed] The host row is an upper bound. Counted by file, 2,334 of
the 3,320 source files hold none of the host words, and they carry
65.3% of the source lines. Inside the 87 host crates, 888 of 1,686
source files and 45.4% of their source lines are free of them.

[inferred] Three limits decide how far the port can go. LLP 0040 and
LLP 0041 already showed the first two, and lanes reported all three
again within ten minutes of starting.

1. **No host call.** K exports a C interface and imports none. More
   than half the lines sit in crates that touch the host. Inside such
   a crate K can own the logic and leave a named host shim. It cannot
   remove the crate's Rust.
2. **No record type across files.** A crate that shares a record
   joins its sources in build order and prefixes its names. That works
   for one crate. Across 309 crates it means recompiling and
   reverifying every dependency with each dependent.
3. **No reusable containers or text.** Each crate restates what
   `String`, `Vec`, `HashMap` and `serde_json` gave Rust. One lane
   owns shared foundations with scalar and slice interfaces.

## How the work is organized

[inferred] The unit of work is a crate. The unit of progress is a Rust
source file with a status (complete, partial, adapter or untouched)
and the highest evidence rung it has passed. Rung 1 is K that builds
and verifies. Rung 2 is agreement with the unmodified Rust crate on
vectors, on all three K builds, with seeded mutations refused. Rung 3
is the crate's unmodified Rust tests and one dependent's tests passing
through a thin adapter over K. Rung 4 is an independent recheck. The
headline figure is source lines owned by K at each rung. Rust tests
stay Rust and stay the oracle. A test file whose every case runs
against K is counted as replayed, separately. One lane owns one crate
directory and writes nowhere else. A crate too large for one
lane has a lead who writes its ownership design and shared types,
then splits the files into groups with one writer each.

[inferred] Work proceeds from the leaves of the dependency graph and
from the most depended-upon crates at once. A lane that needs an
unported dependency ports the part it uses locally and reports it, so
no lane waits. Joining those local copies is integration work.

[inferred] Each lane proves its port in this order. A Rust harness
harvests the inputs of the crate's own tests and fixtures, adds
boundary and seeded random inputs and records Rust's answers. K
replays those vectors on the optimized, sanitized and interpreted
builds. K tests cover only what vectors cannot show. One seeded
mutation per claimed behavior must be refused. Lean verifies, with
residual sites counted. An adapter then runs the unmodified Rust
tests over K. One `check.sh` per crate reruns all of it and writes the
evidence a row rests on. A lane supplies one paired timing workload
and does not tune. The coordinator measures finished crates together
on one machine. A slower K port continues.

[inferred] A crate that touches the host is ported by file. Host-free
files come first. Where the host surface is narrow, K owns the state
machine, issues requests and consumes completions, and a Rust shim
only performs the operation. Where a platform interface is the
substance of a file, the file is left alone.

[inferred] The shared foundations lane publishes numbered snapshots
that other lanes copy unchanged, so that joining copies later is
deduplication. A lead freezes its crate's shared types and ownership
design first. File group lanes start on one large crate only, until
several writers have joined their sources there and one dependent has
consumed the result.

[inferred] A lane's `complete` is a claim. A reviewer from another
model family rechecks each claim against the Rust source and reruns
the checks before the tally counts it.

## First wave

[observed] By 23:33 Pacific on 14 December, 42 lanes run on eight
machines, each an Astra 6.3 session with its own copy of both pins.
They cover 55 crates holding 359,141 lines, 12.8% of the total.
Thirty-six lanes take whole crates from the leaves. Five lead the
largest shared crates: `plan`, `engine/core`, `game/core`,
`layout/api` and `contract/syntax`. One owns the shared foundations.
Twenty lanes run on three x86-64 Linux machines, where the earlier
trials built K but could not run it. On each of the three a K test
passes on the optimized build, the sanitizer build and Pilot. One of
them has no LLVM linker, so GNU ld links its test executables and it
cannot run wasm32.

## What to expect by the deadline

[observed] [LLP 0041](0041-before-parallel-ports.research.md#starting-point-for-the-next-coordinator)
records sixteen partial game files, the framework overlays and no
complete crate.

[inferred] This effort will not finish 2.8 million lines in 46 hours. A realistic result is the self-contained crates
complete with verified evidence, substantial complete file groups
inside the largest shared crates, and a measured list of what blocks
the rest. The tally will say which is which.

[inferred] The largest risk is counting. A partial port reported as
complete, or lines of K reported as Rust removed, would mislead the
next decision more than slow progress would. The second risk is forty
private copies of the same helper that never join. The third is that
the first host-boundary crate shows the shim is most of the crate.

## Review and decisions

[observed] The first draft of this study, the first lane rules and
LLP 0041 went as one packet, independently and once, to Astra 6.3,
Fable through the Claude CLI and Neon through OpenRouter. The records
carry the packet's digest. The lanes were already running.

| Astra 6.3 | Fable | Neon |
|---|---|---|
| [Review](reviews/0042-plan1.astra.md) | [Review](reviews/0042-plan1.fable.md) | [Review](reviews/0042-plan1.neon.md) |

[inferred] These are the coordinator's decisions after the review.
The text above already reflects them.

| Question | Panel | Decision |
|---|---|---|
| Restating Rust tests in K | All three: use the Rust tests as the oracle, differential first. | Adopted. Lanes were stopped and resumed on the revised rules 13 minutes after starting. |
| K on x86-64 Linux | All three: prove it runs before trusting those lanes. | Ran it. All three machines pass on all three builds. |
| One unit end to end | All three: no crate has been through the whole pipeline and review capacity is unsized. | Adopted. The smallest crates go through every rung and an independent recheck first, and their measured cost sizes the rest. Claims freeze eight hours before the deadline. |
| What progress means | Astra and Fable: a file count cannot tell translated from integrated. | Adopted as the rungs above. |
| Private copies | All three: local copies will not join by themselves. | Adopted as numbered snapshots copied unchanged, and an early joined slice of foundations, a leaf and its dependent. |
| Crates that touch the host | Astra and Fable: port now, by file. Neon: stay out until K can call the host. | Port by file, with one pilot of a K state machine driven by a Rust shim. |
| The five largest shared crates | Astra and Fable: port now, design and shared types first. Neon: wait for record imports. | Leads continue. No file group lanes until joining is proven on one crate. Neon's objection stands as the main risk. |
| The compiler team | Neon: task it now, since the limits are known. | Adopted. A verified, ranked list goes to it. It published record sharing for flat integer records at 23:34 Pacific, which is being validated for the lanes. |

[inferred] Not adopted: lanes pushing branches to a shared service.
The coordinator fetches every lane branch at each integration, which
gives the same early visibility without a second writer to any branch.
