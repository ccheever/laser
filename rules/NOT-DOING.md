# What Fire Does Not Do

## The current bar

Keep one coherent language and toolchain design, preserve its rationale, and
verify repository structure in under 60 seconds. Fire currently has no runnable
compiler. Implementation milestones and their exact language subset remain to
be chosen; the design RFC describes intent rather than delivered behavior.

## Not building in this adoption

- A compiler, runtime, or backend. This change installs the working process.
- A separate scripting language. The design's light tier is TypeScript.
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
- No speculative subsystem LLPs beyond the root and the migrated design.
- No required panel or multi-model review for routine edits.
- No duplicate live issue tracker, boards, sprints, assignment system, or scoring registry.
- No lane manifests, authority maps, debt ledgers, or per-PR process metadata.
- No additional dependency manager or application framework just for repository checks.
- No global skill installation, automatic upstream updates, or overwriting locally edited skills.
- No gates slower than 60 seconds; slower verification must run asynchronously.
- No copying the entire upstream LLP corpus into Fire's working set.

## Deliberately worse

The initial scope is small, the language is unstable, and compatibility and
migration support are deferred before 1.0. The first product budget is provisional
until a runnable Pilot workload can be measured. Foundation stays empty while
the root is Draft, rather than presenting generated rationale as ratified truth.

## Moving something off this list

Name what it unblocks and what work or apparatus it displaces in the same change.
Update the relevant LLP when the actual design changes.
