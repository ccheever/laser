# What Fire Does Not Do

## The current bar

Keep one coherent language and toolchain design, preserve its rationale, and
verify repository structure in under 60 seconds. Fire currently has no runnable
compiler. LLP 0001 Part 8 proposes workload-led milestones for replacing Rust and
TypeScript in exact2 and snapback4. They are not an assigned implementation
project; the design RFC describes intent rather than delivered behavior.

## Not building in this adoption

- A compiler, runtime, or backend. This change installs the working process.
- A separate Fire scripting dialect or a permanent TypeScript-only application
  tier. One Fire source language is the goal; JavaScript/TypeScript is an
  interop surface while adoption proceeds.
- A replacement package registry. npm stores packages; forge is a proposed layer over it.
- A custom package publishing service or npm scope registration.
- A choice of implementation language or compiler framework by implication from these tools.
- A full native/LLVM backend, remote kiln cache, GPU compiler, or SMT solver integration.
- A web UI for forge or Pilot, or a hosted deployment.
- Claims that sample syntax is accepted, that contracts are proved, or that performance targets are already met.

The larger compiler, cache, verification, and interop ideas remain in LLP 0001
as proposals. Mentioning them there does not allocate an implementation project.

## Process not doing

- No document-before-code gate or requirement to implement every item in an RFC.
- No speculative subsystem LLPs without an authorized research/design task.
  The current corpus and its revision are requested language planning.
- No required panel or multi-model review for routine edits.
- No duplicate live issue tracker, boards, sprints, assignment system, or scoring registry.
- No lane manifests, authority maps, debt ledgers, or per-PR process metadata.
- No additional dependency manager or application framework just for repository checks.
- No global skill installation, automatic upstream updates, or overwriting locally edited skills.
- No gates slower than 60 seconds; slower verification must run asynchronously.
- No copying the entire upstream LLP corpus into Fire's working set.

## Deliberately worse

The initial implementation scope is small and the language is unstable. Legacy
Fire-version compatibility is deferred before 1.0; adapters to incumbent
languages and preservation of application wire/storage data are adoption needs. The first product budget is provisional
until a runnable Pilot workload can be measured. Foundation stays empty while
the root is Draft, rather than presenting generated rationale as ratified truth.

## Moving something off this list

Name what it unblocks and what work or apparatus it displaces in the same change.
Update the relevant LLP when the actual design changes.

## Scope clarification — 2026-10-20

ccheever requested a review and revision toward replacing Rust and TypeScript
across exact2, snapback4, and our software. This authorizes the planning update
and displaces the permanent TypeScript light-tier assumption. It unblocks
application-language, host-runtime, and migration design. A compiler, consumer
repo rewrites, new checks, a new registry, GPU/hardware backends, and remote
cache infrastructure remain unallocated. Broad product scope is not an
instruction to build all mechanisms together.
