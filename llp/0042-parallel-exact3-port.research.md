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

[inferred] Three limits decide how far the port can go. They are
hypotheses until a lane reports each with a reproducer.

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

[inferred] The unit of work is a crate and the unit of progress is a
Rust file with one status: complete, partial, adapter or untouched.
A crate is complete when every file is, tests included. One lane owns
one crate directory and writes nowhere else. A crate too large for one
lane has a lead who writes its ownership design and shared types,
then splits the files into groups with one writer each.

[inferred] Work proceeds from the leaves of the dependency graph and
from the most depended-upon crates at once. A lane that needs an
unported dependency ports the part it uses locally and reports it, so
no lane waits. Joining those local copies is integration work.

[inferred] Each lane proves its port in this order: the crate's own
tests restated in K and run on optimized, sanitized and interpreted
builds; a differential test against the unmodified Rust crate on
matched inputs; one seeded mutation per claimed behavior that the
tests refuse; Lean verification with residual sites counted; then one
timing and memory baseline against equivalent optimized Rust.
A lane does not tune. A slower K port continues.

[inferred] A lane's `complete` is a claim. A reviewer from another
model family rechecks each claim against the Rust source and reruns
the checks before the tally counts it.

## First wave

[observed] At 23:29 Pacific on 14 December, 33 lanes run on six
machines, each an Astra 6.3 session with its own copy of both pins.
They cover 42 crates holding 299,202 lines, 10.7% of the total.
Twenty-seven lanes take whole crates from the leaves. Five lead the
largest shared crates: `plan`, `engine/core`, `game/core`,
`layout/api` and `contract/syntax`. One owns the shared foundations.
Thirteen lanes run on x86-64 Linux, where the earlier trials built K
but could not run it.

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

## Review

No review of this document has been received.
