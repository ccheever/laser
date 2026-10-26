<a id="llp-0003-what-fire-can-learn-from-other-languages-and-toolchains"></a>

# LLP 0003: What Laser can learn from other languages and toolchains

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Sunfish, Pilot, Chandler, Interop
**Author:** ccheever / Claude Fable 5.1 (research draft); Codex (replacement review and parallel research synthesis)
**Date:** 2026-10-20
**Related:** LLP 0000, LLP 0000.000, LLP 0001, LLP 0002

## Summary

[confirmed] ccheever, 2026-10-20: review and revise the research and planning
for Laser to replace Rust and TypeScript across our software; consider
developer-selected memory models for different work. The later clarification
proposed **replacement in exact2 and snapback4 as the concrete project goal**.
The choice of policies and their semantics remains open.

[confirmed] ccheever, 2026-10-20: added Exposé to the target products, then
requested research agents to investigate the additional languages and systems
suggested in discussion as sub-LLPs of this master. Entries 022–031 cover
Plan 9/Acme, Inferno/Limbo, Singularity/Midori, Smalltalk/Pharo, Pony,
Cap’n Proto RPC, Project Oberon, Hazel, Lustre, and Bloom/CALM.

[confirmed] ccheever, 2026-10-20: requested research agents for all fifteen
additional software workload areas suggested in discussion: networking,
desktop applications, ML runtimes, embedded control, business applications,
cryptography, browsers, scientific computing, distributed orchestration,
local-first collaboration, storage/backup, engineering/GIS, developer tools,
foundational libraries, and text/document infrastructure.

[inferred] This adds comparative research for Laser's broader ambition. Each
report separates using an incumbent library, embedding Laser in its host, and
implementing a demanding subsystem, then proposes a bounded experiment.
The existing product completion criteria remain the implementation target;
these research examples do not allocate ports or ratify language features.

[inferred] The revised conclusion is to test **one language spanning application
and systems code**, with explicit sharing, storage, and resource contracts.
A native codec alone cannot establish that Laser can replace TypeScript. A
comfortable JS application alone cannot establish that it can replace Rust.
Start with a small retained-state/callback workload that composes memory
policies, then run the same core natively and test a real systems boundary.
The experiment sequence is in [LLP 0001 Part 8](0001-fire-language-design.rfc.md#part-8-a-pragmatic-path).

[inferred] Prioritize research by obstacles to those three product goals.
The first slices establish feasibility; the
[completion criteria](0001-fire-language-design.rfc.md#84-definition-of-success)
cover the remaining application and systems code and a sustained development
benefit in the target products. Wider use is a later ambition. A feature need not be
built merely because it would help a general-purpose language compete elsewhere.

[inferred] Preserve the useful research without turning every borrowed feature
into a requirement. Short feedback, explicit boundaries, useful diagnostics,
controlled nondeterminism, and incremental adoption survive the review.
Universal no-GC/no-runtime rules, a permanent TypeScript application tier,
complete proof automation, and a custom backend before an application works do
not. This corpus proposes experiments, not a compiler implementation schedule.

## Sub-LLPs

| Number | Subject | File |
|---|---|---|
| 0003.000 | Void Zero's Rust port of the TypeScript compiler | [0003.000](0003.000-void-zero-rust-typescript-port.research.md) |
| 0003.001 | Bun, ahead-of-time TypeScript, and Laser as a runtime implementation language | [0003.001](0003.001-bun-and-aot-typescript.research.md) |
| 0003.002 | Rust | [0003.002](0003.002-rust.research.md) |
| 0003.003 | Zig | [0003.003](0003.003-zig.research.md) |
| 0003.004 | Go | [0003.004](0003.004-go.research.md) |
| 0003.005 | Jai | [0003.005](0003.005-jai.research.md) |
| 0003.006 | MoonBit — prior art and SQLite reader experiment | [0003.006](0003.006-moonbit.research.md) |
| 0003.007 | Odin | [0003.007](0003.007-odin.research.md) |
| 0003.008 | C++ | [0003.008](0003.008-cpp.research.md) |
| 0003.009 | D | [0003.009](0003.009-d.research.md) |
| 0003.010 | Vercel's agent-first language experiments | [0003.010](0003.010-vercel-agent-first-language.research.md) |
| 0003.011 | TigerBeetle and Tiger Style | [0003.011](0003.011-tigerbeetle-tiger-style.research.md) |
| 0003.012 | Harmonic's Aristotle (Lean-checked AI prover) | [0003.012](0003.012-harmonic-aristotle.research.md) |
| 0003.013 | Mojo | [0003.013](0003.013-mojo.research.md) |
| 0003.014 | Swift | [0003.014](0003.014-swift.research.md) |
| 0003.015 | LLVM and MLIR | [0003.015](0003.015-llvm-and-mlir.research.md) |
| 0003.016 | Contract (exact2) | [0003.016](0003.016-exact2-contract.research.md) |
| 0003.017 | Quarry (Snapback4) | [0003.017](0003.017-snapback4-quarry.research.md) |
| 0003.018 | Erlang, BEAM, and Elixir | [0003.018](0003.018-erlang-beam-elixir.research.md) |
| 0003.019 | Verification and effect languages: Verus, Dafny, SPARK, Koka, Austral, Roc, Hylo, Unison, Carbon | [0003.019](0003.019-verification-and-effect-languages.research.md) |
| 0003.020 | Software-specific silicon: Taalas, Etched, HLS, CIRCT | [0003.020](0003.020-software-specific-silicon.research.md) |
| 0003.021 | Quarry's types, shapes and generated TypeScript | [0003.021](0003.021-quarry-types-and-generated-typescript.research.md) |
| 0003.022 | Plan 9 and Acme: namespaces, service composition, and tool protocols | [0003.022](0003.022-plan9-and-acme.research.md) |
| 0003.023 | Inferno and Limbo: typed modules and portable execution | [0003.023](0003.023-inferno-and-limbo.research.md) |
| 0003.024 | Singularity and Midori: checked protocols and failure boundaries | [0003.024](0003.024-singularity-and-midori.research.md) |
| 0003.025 | Smalltalk and Pharo: live development and inspectable execution | [0003.025](0003.025-smalltalk-and-pharo.research.md) |
| 0003.026 | Pony: reference capabilities and concurrent ownership | [0003.026](0003.026-pony.research.md) |
| 0003.027 | Cap’n Proto RPC: authority and promise pipelining | [0003.027](0003.027-capn-proto-rpc.research.md) |
| 0003.028 | Project Oberon: a compact language, compiler, and system | [0003.028](0003.028-project-oberon.research.md) |
| 0003.029 | Hazel: typed holes and useful incomplete programs | [0003.029](0003.029-hazel.research.md) |
| 0003.030 | Lustre: clocks, deterministic reactions, and temporal contracts | [0003.030](0003.030-lustre.research.md) |
| 0003.031 | Bloom and CALM: monotonicity and coordination | [0003.031](0003.031-bloom-and-calm.research.md) |
| 0003.032 | Network infrastructure: Envoy, HAProxy, and curl | [0003.032](0003.032-network-infrastructure.research.md) |
| 0003.033 | Rich desktop applications: Zed/GPUI, LibreOffice, and Krita | [0003.033](0003.033-rich-desktop-applications.research.md) |
| 0003.034 | ML runtimes: PyTorch, llama.cpp, and ONNX Runtime | [0003.034](0003.034-ml-accelerator-runtimes.research.md) |
| 0003.035 | Distributed orchestration: Temporal, Kubernetes, and NATS | [0003.035](0003.035-distributed-orchestration.research.md) |
| 0003.036 | Embedded control: Zephyr, PX4, and FreeRTOS | [0003.036](0003.036-embedded-robotics.research.md) |
| 0003.037 | Business applications: ERPNext, Zulip, and Odoo | [0003.037](0003.037-business-applications.research.md) |
| 0003.038 | Storage and backup: restic, OpenZFS, and Ceph | [0003.038](0003.038-storage-backup.research.md) |
| 0003.039 | Cryptography and security: libsodium, BoringSSL, and OpenSSH | [0003.039](0003.039-cryptography-security.research.md) |
| 0003.040 | Web browsers: Chromium, Firefox, and Servo | [0003.040](0003.040-web-browsers.research.md) |
| 0003.041 | Scientific computing: PETSc, OpenFOAM, and SciPy | [0003.041](0003.041-scientific-computing.research.md) |
| 0003.042 | Local-first collaboration: Automerge, Yjs, and editors | [0003.042](0003.042-local-first-collaboration.research.md) |
| 0003.043 | Developer tools: rust-analyzer, Git, ripgrep, and Bazel | [0003.043](0003.043-developer-tools.research.md) |
| 0003.044 | Engineering and GIS: KiCad, FreeCAD, and QGIS | [0003.044](0003.044-cad-engineering-gis.research.md) |
| 0003.045 | Foundational libraries: Cap’n Proto, simdjson, and zstd | [0003.045](0003.045-foundational-libraries.research.md) |
| 0003.046 | Text and documents: HarfBuzz, ICU, and Typst | [0003.046](0003.046-text-document-infrastructure.research.md) |
| 0003.047 | Verification infrastructure, target semantics, and specification fidelity | [0003.047](0003.047-verification-infrastructure.research.md) |
| 0003.048 | Bend 2: laws, proofs, and an affine parallel runtime | [0003.048](0003.048-bend.research.md) |

## Method

[observed] The original entries record web research and local product documents
from 2026-10-20. This revision read the planning corpus, reconciled each entry's
summary and Laser conclusions, inspected additional consumer source, and
rechecked primary sources for load-bearing corrections. It did **not** reproduce
the original external benchmarks or independently revalidate every historical
figure, release claim, secondary quotation, or link. Those remain attributed
reports with the limitations recorded in each entry's Confidence section.
Absence of evidence found in that research is not proof that evidence does not
exist. Historical evaluations of earlier LLP wording are not current decisions.

[observed] The consumer snapshots and inspected files are recorded in
[exact2](0003.016-exact2-contract.research.md#replacement-workloads) and
[snapback4](0003.017-snapback4-quarry.research.md#replacement-workloads).
Inspection establishes workload shape, not performance, production correctness,
or the feasibility of a Laser migration. No consumer source was changed.

[observed] For entries 022–031, nine delegated research agents authored 022–030;
the coordinator authored Bloom/CALM (031), and a separate research agent audited
its load-bearing claims against the six primary papers. The coordinator read
the ten reports, reconciled comparisons with the current Laser drafts, and
spot-checked primary evidence. This was research delegation and source checking,
not a new panel or independent reproduction. Each child records sources,
uncertainty, Laser-specific costs, and two bounded proposed experiments. Four
consolidated host/model probes now have
[recorded results](0001.016-prior-art-integration.rfc.md#10-experiment-results-and-design-consequences);
the twenty individual proposals were not all executed and no language feature
was ratified. The master
indexes the completed children while their individual working-set links are
archived to preserve the 15-document cap.

[inferred] Use external results to select a mechanism to test, not to predict
Laser's speedup, model success rate, proof cost, or implementation duration.
Keep three distinctions visible: author-reported versus reproduced results;
implemented behavior versus design proposals; and language mechanisms versus
the libraries, runtime, tooling, and training corpus around them.

## Governing context

[observed] Orientation begins with [LLP 0000](0000-fire.explainer.md), the empty
`foundation/`, and the relative links in `current/`. All language proposals are
Draft. [Rules](../rules/RULES.md) and [scope](../rules/NOT-DOING.md) govern this
planning change. Only implemented specs bind; no compiler build command or
new merge gate follows from these recommendations. The current-set cap remains
15, and the existing repository check is `npm run check`.

[inferred] Extend the covering documents. LLP 0001 owns the integrated design
and milestones; its schema and variants children own those boundaries;
LLP 0002 owns verification; this parent owns research synthesis; LLP 0004 ranks
longer-term opportunities. The sub-LLPs preserve evidence. They are not separate
live plans or implementation trackers.

## Software workload synthesis — 2026-10-20

[observed] Three research workers completed the fifteen surveys in entries
032–046. They inspected primary documentation and selected source; each report
records its evidence and limitations. The parent intake read the reports,
checked local document links, and reconciled overlaps with the AOT-runtime,
GPU, and version-control drafts. No workload experiment or performance
measurement ran during those surveys. These reports remain Draft research, indexed here after
intake rather than occupying fifteen additional current-document slots.

[observed] The subsequent authorized experiment ran lifecycle, revisioned-query,
and durable-publication probes on Hetzner. Its corrected candidates and thirteen
deliberately broken controls are recorded in the
[result report](../experiments/0001.015-workload-contracts/REPORT.md).
[LLP 0001.015](0001.015-cross-workload-contracts.rfc.md) maps those bounded
results to existing Laser rules and candidate product fixtures for a later
design pass; broader survey hypotheses remain separate. This is surrogate
host-code evidence, not an implemented Laser compiler or a test of every workload
surveyed.

[inferred] The strongest common demands concern boundaries between ordinary
application state and demanding subsystems. The following are candidate
contracts to test across workloads, not fifteen new language facilities.

| Shared demand | Evidence and consequence for Laser |
|---|---|
| Separate storage ownership, temporary access, and completion | [Networking](0003.032-network-infrastructure.research.md), [ML](0003.034-ml-accelerator-runtimes.research.md), and [foundational libraries](0003.045-foundational-libraries.research.md) distinguish retained backing, borrowed views, reusable scratch, and in-flight work. Closing or cancelling an operation does not immediately permit reusing its buffers. Measure retention as well as allocations and copies. |
| Publish results against the state that produced them | [Desktop applications](0003.033-rich-desktop-applications.research.md), [developer tools](0003.043-developer-tools.research.md), and [CAD/GIS](0003.044-cad-engineering-gis.research.md) need dependency tracking and revision checks. A memory-safe result can still be stale after an edit, undo, or configuration change. Immutable inputs alone do not establish correct publication. |
| Represent durable outcomes and authority explicitly | [Distributed orchestration](0003.035-distributed-orchestration.research.md), [business applications](0003.037-business-applications.research.md), [storage](0003.038-storage-backup.research.md), and [collaboration](0003.042-local-first-collaboration.research.md) separate local cleanup, external commit, delivery, replay, and permission. Local determinism or replica convergence does not imply a durable authorized business result. |
| Make foreign-runtime obligations expressible | [Browsers](0003.040-web-browsers.research.md) expose roots, collection, reentry, and host affinity; desktop and scientific hosts add event-loop and collective-progress rules. Bindings need maintained ownership and execution contracts beyond mechanically matching ABI signatures. |
| Preserve domain representations and dependency identities | [Text/document infrastructure](0003.046-text-document-infrastructure.research.md) separates bytes, code units, graphemes, glyphs, fonts, and source generations. CAD/GIS adds units and coordinate systems; collaboration adds replicated identities. Newtypes, codecs, and versioned libraries should carry these distinctions without putting domain algorithms in the grammar. |
| State boundedness, numerical, and security guarantees separately | [Embedded control](0003.036-embedded-robotics.research.md), [scientific computing](0003.041-scientific-computing.research.md), and [cryptography](0003.039-cryptography-security.research.md) need different evidence: bounded execution, convergence/numerical contracts, and compiled-code leakage/erasure behavior. One purity, determinism, or safety annotation cannot establish all three. |

[inferred] First consolidate the shared mechanisms in their existing proposal
homes: scoped access and resource retirement in the language draft, host
obligations in interop, accelerator contracts in LLP 0001.013, and durable
publication/retained buffers in LLP 0001.014. The surveys provide additional
acceptance cases; they do not demonstrate those designs are implemented or
complete. Native thread primitives, foreign affinity, and convenient safe
retained views still need concrete API and implementation evidence.

[inferred] Three small experiment families offer useful coverage before
whole-project ports: a bounded callback-driven component with delayed
retirement; an editable dependency graph with undo and stale-result rejection;
and durable publication with a lost response or crash at each boundary. Use
the per-report baselines and independent correctness oracles. Keep specialized
experiments for real-time execution, numerical kernels, crypto, and text
conformance: passing a shared lifecycle experiment cannot establish those
domain guarantees.

[inferred] Assess three adoption levels independently: calling an incumbent
library, embedding a Laser component in its host, and implementing demanding
internals. For each, measure correct behavior, runtime and retained-memory
cost, native glue, edit-to-result latency, and agent repair effort on the same
maintenance change. A successful wrapper establishes an adoption path, while
the broader ambition needs evidence from internals too. These proposals
supplement the existing product experiments; they do not create a new porting
schedule or replace the product completion criteria.

## Cross-cutting lessons

### 1. Application behavior is part of the core problem

[inferred] exact2 includes TS fetch/data transformations and retained state as
well as a Rust compiler and rendering hosts. snapback4 includes a TS live client
as well as a Rust value/query/device core. Keep the product DSLs as product
interfaces; replace implementation and application code incrementally. Preserve
wire values, storage, cancellation, callback ordering, and rollback. Count
remaining Rust libraries and handwritten adapters when reporting replacement.

### 2. Several memory policies need one compositional contract

[inferred] Rust, Swift, Koka, Hylo, Go, Odin, and the BEAM illustrate different
tradeoffs; no entry demonstrates the whole desired combination. Distinguish
access/sharing from storage/reclamation and resource ownership. Let types and
regions expose policy; module defaults resolve declarations, never reinterpret
imported types. Start with a few legal combinations. Explicit promotion,
checked borrows, and owned handles are the proposed seams. Files, tasks, and
subscriptions close independently of collection. Cycles, reentry, pending I/O,
and long-lived retention are first experiments, not deferred library details.

### 3. The fastest useful loop includes diagnostics and host behavior

[inferred] A pure expression REPL is useful but insufficient. Include parsing,
checking, edits, tests, error explanation, source maps, I/O adapters, and callback
execution. Compare total agent time, tokens, repair attempts, and correctness
against incumbent Rust/TS plus inexpensive tooling improvements. Report cold
and warm starts separately. Training-data anecdotes and microbenchmarks cannot
establish an agent advantage on unfamiliar stateful code.

### 4. Incrementality is a dependency-correctness problem

[inferred] Explicit public interfaces help local checking; they are not the
whole cache key. Inlining, specialization, comptime, layout, compiler/target
configuration, and imported bodies create dependencies too. Symbol identity for
edits differs from a content hash for artifacts. Start with a correct local
build and clean-versus-incremental comparisons when incrementality is added.
Use Pilot and one existing backend first. Defer a custom native debug backend,
distributed cache, self-hosting, and universal constant edit-time claims.
C++20 has module interface units; its historical header costs do not establish
that all modern C++ lacks interfaces.

<a id="5-check-effects-at-fire-boundaries-and-model-foreign-trust-explicitly"></a>

### 5. Check effects at Laser boundaries and model foreign trust explicitly

[inferred] Infer locally, expose effects and constraints in exported signatures,
and test higher-order callbacks. An annotation on an arbitrary Rust/C/JS
function does not confine it. Bindings need declared ownership, retention,
reentry, threading, failure, and authority assumptions; actual containment
needs an appropriate host boundary. Native libraries and browser APIs are
adoption requirements. A build without scripts still needs declared inputs,
pinned dependencies, and controlled environment/tool behavior to be reproducible.

### 6. Verification claims must name their scope

[inferred] Static safety, runtime assertions, tests, bounded exploration, and
proofs give different evidence. A timeout is unknown, not a counterexample.
A Lean theorem establishes its statement under its assumptions; a model proof
does not prove compiler lowering or native/JS/Wasm code automatically. Build a
small executable semantics and differential oracle early, then choose valuable
properties. Verus and Lean results support prover experiments; neither proves
that arbitrary app verification becomes cheap. Do not impose a universal proof
ratio, a blanket Mathlib ban, or multiple proof kernels as initial requirements.

### 7. Types reduce duplicated schemas only with an explicit wire contract

[inferred] Restrict automatic schema export to wire-representable data. Distinguish
in-memory types, JS values, JSON, and stored bytes. Define optional-field versus
null semantics, exact integers, Unicode units, unknown fields, versioning, and
resource limits. JSON Schema cannot express every refinement; report missing
coverage. Preserve incumbent formats through adapters. Canonical encoding is a
named format contract, not just a deterministic traversal of fields.

### 8. Specialization is a later measured capability

[inferred] Tiger constraints, SIMD, GPU execution, tuned variants, and hardware
export can serve particular modules. They do not set the language-wide memory
policy. Purity alone does not prove race freedom, associativity, bounded work,
GPU portability, constant time, or synthesizability. Demand a workload and a
fallback/unsupported-target contract. Keep approximation separate from exact
semantics. These facilities must not delay the first useful application.

## Disposition of the research

[inferred] This table is the revision's assessment; “test” means an experiment
in LLP 0001, not a new implementation commitment.

| Entry | Retain or test | Retire or defer as a Laser requirement |
|---|---|---|
| 000 | Native tooling, differential corpus, cache correctness | Reimplementing the TS checker; transferring reported rewrite duration |
| 001 | Boundary validation, integrated CLI, incumbent controls; guest-heap/FFI and AOT runtime probes | Treating draft AOT as shipped, GC absence as an application advantage, or Laser's semantics as JS compatibility |
| 002 | Static safety, diagnostics, explicit errors, Rust library bridge | A complete checker by decree; guaranteed architectural 10x |
| 003 | Allocator/I/O visibility, bounded inspectable comptime | Manual discipline as safety; custom backend first |
| 004 | Import artifacts, simple libraries, runtime cost measurement | GC forbidden in Laser; npm replaced by Go's dependency rules |
| 005 | Frame/region layouts and authoring experiments | Unverified speed targets or unrestricted comptime |
| 006 | Cross-target conformance, agent feedback, interface generation | Wasm-GC size claims applied to linear-memory binaries |
| 007 | Library/descriptor alternatives to metaprogramming | Whole feature catalogs or hidden allocator authority |
| 008 | Explicit compilation/ABI boundaries | “C++ has no interface units”; full comptime on day one |
| 009 | Checked defaults and composable libraries | A second restricted dialect or safety hidden in defaults |
| 010 | Version-matched docs, guarded edits, controlled agent evaluation | Graph database as source; cold score as causal proof |
| 011 | Optional bounded/no-allocation profiles, deterministic simulation | Tiger rules on all apps or style rules treated as proofs |
| 012 | Fixed-statement prover experiments, disproof and trust reporting | Lean monopoly or automatic correctness of deployed code |
| 013 | Explicit capture/ownership, specialization costs | Origins as elimination of lifetime reasoning; GPU-first scope |
| 014 | Local inference, isolation, mixed ownership/managed data | Target-dependent public contracts; invisible specialization cost |
| 015 | Semantic IR, existing native backend, measured compilation | Custom backend before workload or MLIR mandatory/forbidden |
| 016 | Honest checks, executable semantics, actual exact2 app and systems slices | Applying a total UI DSL's constraints to all Laser programs |
| 017 | Refusal traces, replay, shared core and live-client behavior | Assuming the Quarry core represents the entire product |
| 018 | Isolation and explicit cleanup/supervision, callback fairness | Free BEAM semantics from arenas; universal callback time budget |
| 019 | Effects, resource types, model-based proof, managed-policy experiments | Universal 80% proof success; interface-only cache keys |
| 020 | Revisit static accelerator export with a real customer workload | Free hardware portability from bounded loops |
| [022](0003.022-plan9-and-acme.research.md) | Per-process service views, composable tool protocols, explicit cancellation fences | Filesystem-shaped APIs everywhere; namespace substitution as confinement |
| [023](0003.023-inferno-and-limbo.research.md) | Typed module boundaries and explicit execution environments | Module loading as state migration; channels as isolation or determinism |
| [024](0003.024-singularity-and-midori.research.md) | Protocol states, exclusive graph transfer, tested failure domains | Message typing as deadlock freedom; a task label as containment |
| [025](0003.025-smalltalk-and-pharo.research.md) | Semantic inspection, programmable debugging, inspectable retained state | Snapshot restoration as replay fidelity; unrestricted live-frame repair |
| [026](0003.026-pony.research.md) | Recursive transfer checks and isolated-graph experiments | All six reference modes by default; zero-copy messages as zero runtime cost |
| [027](0003.027-capn-proto-rpc.research.md) | Narrow remote capabilities, eligible promise pipelines, explicit remote lifetimes | Arbitrary scalar pipelining; cancellation as rollback or resource retirement |
| [028](0003.028-project-oberon.research.md) | Compiled interfaces, measured cheap checking, loader/runtime co-design | Historical compiler size as modern performance evidence; import counts as reload safety |
| [029](0003.029-hazel.research.md) | Useful incomplete states, error provenance, type-directed context | Partial evaluation as a passed test; pure resumption laws applied to host effects |
| [030](0003.030-lustre.research.md) | Explicit reaction boundaries, clocks, temporal observers | Logical ticks as physical deadline guarantees; a synchronous runtime for every application |
| [031](0003.031-bloom-and-calm.research.md) | Stable-query evidence, merge laws, explicit completeness and invariants | Convergence as safe authorization; automatic coordination-free execution |

## Synthesis of the additional systems research

[observed] [LLP 0001.016](0001.016-prior-art-integration.rfc.md) is the
requested follow-up RFC for all ten reports below. It compares their lessons
with Laser's current design, recommends amendments, and consolidates experiments.
Its [result report](../experiments/0001.016-prior-art/REPORT.md) records the four
bounded probes, original evidence, instrument corrections, and interpretation.
The subsequently requested [integration pass](0001.016-prior-art-integration.rfc.md#6-amendment-map-and-implementation-order)
now carries the supported contracts into the main drafts. Measurements and
integration ratify no specification or language feature.

[inferred] **The nearest opportunity is a better agent feedback loop.**
[Hazel](0003.029-hazel.research.md),
[Pharo](0003.025-smalltalk-and-pharo.research.md), and
[Acme](0003.022-plan9-and-acme.research.md) approach the same problem from
different directions: known facts during incomplete edits, inspectable running
objects, and tools that compose through explicit protocols. Together they
suggest testing the existing query/edit/debug interface on complete repair
tasks. Return revisions, unknowns, retained objects, and the evidence behind
an answer. Measure correct completions and total context/repair cost; editor
convenience and a narrow model benchmark cannot establish a Laser-wide gain.
The current drafts already contain partial queries and scoped test results;
research should sharpen those contracts rather than duplicate them.

[inferred] **Authority, ownership, and failure isolation need separate answers.**
[Plan 9](0003.022-plan9-and-acme.research.md) contributes service views;
[Cap’n Proto](0003.027-capn-proto-rpc.research.md) contributes delegated
remote references; [Pony](0003.026-pony.research.md) and
[Singularity/Midori](0003.024-singularity-and-midori.research.md) contribute
graph and process boundaries. None substitutes for the others. For an Exposé
service or product worker, test who can call it, which aliases survive a
transfer, what happens after cancellation or a trap, and who eventually
retires its resources. Laser's language draft now excludes orderly Laser cleanup
after fatal traps and requires failure-domain isolation. Host probes exercised
surviving-state protection and pending retirement; the remaining validation is
the actual product boundary on each claimed Laser target.
Preserve the distinction between an ordinary recoverable error, logical close,
remote outcome, and physical retirement.

[inferred] **A compact compiler still needs precise lifecycle dependencies.**
[Oberon](0003.028-project-oberon.research.md) and
[Inferno](0003.023-inferno-and-limbo.research.md) make module contracts concrete,
but neither supplies Laser's retained-callback reload semantics by analogy.
Test interface reuse separately from executable reuse, and loading separately
from quiescence, migration, and retirement. Their runtime choices are evidence
for particular systems; Laser still needs native, browser, and OS boundaries,
an inexpensive checked path, and an optimization ceiling.

[inferred] **Determinism has several useful scopes.**
[Lustre](0003.030-lustre.research.md) concerns reactions to logical inputs;
[Bloom/CALM](0003.031-bloom-and-calm.research.md) concerns conclusions as
distributed information grows. Neither is interchangeable with Laser's replay
of one concrete execution. Begin with product library contracts and small
reference models: input sampling and lateness for reactive work, merge laws
and completeness for replicated work. Require the same application invariants
as the incumbent before comparing waits or execution cost. These are targeted
experiments, not a requirement to combine all ten systems into one language.

[observed] The matched presentation/repair, service, dependency/replacement,
and law-model probes have run. Presentation alone produced no efficiency gain;
both repair arms passed 12/12 saved submissions under the corrected secondary
audit. The [results](0001.016-prior-art-integration.rfc.md#10-experiment-results-and-design-consequences)
preserve original evidence and distinguish the grader correction from new
model trials.

[inferred] The next useful evidence is a real product slice using genuine
semantic context and an enforceable failure/resource boundary. Carry the
dependency and law counterexamples forward where that slice needs them.
Mutable graph transfer, cycle collection, RPC pipelines, and Laser-target
recovery remain unrun follow-ups. This ordering neither assigns compiler work
nor requires all twenty child experiments; their baselines and falsifiers
remain available for the corresponding product need.

## Panel findings — 2026-10-20

[observed] **Panel:** integrated replacement direction and selectable memory
policies; GPT (Astra), Claude (Fable), Grok; two passes. Optional Muse was
unavailable: the requested model could not be started. All three required
families returned on both passes. They received identical input within each
pass and no other seat's answer. The second pass followed the change from a
systems-led language with a TS tier to one application-and-systems language
with composable memory policies. Exact inputs and unabridged outputs are in
[GPT](reviews/0001-fire-language-design.gpt.md),
[Claude](reviews/0001-fire-language-design.claude.md), and
[Grok](reviews/0001-fire-language-design.grok.md).

- **Direction:** all three supported the revised direction and a small first
  application experiment. This is advice, not acceptance or implementation proof.
- **Agreed:** retained state, callbacks, resource closure and policy transitions
  belong in the first slice; a codec-only pilot would miss the largest risk.
  Storage policy cannot silently redefine access or cleanup across targets.
- **Single-seat hypotheses:** Claude favored a managed reference abstraction
  across targets and insisted on an early cycle strategy. The source inspection
  supports testing shared state, but does not establish a specific collector.
  The revised experiment fixes a retention strategy per arm. GPT emphasized
  foreign authority; the Rust FFI guidance supports treating annotations as
  trust declarations, not containment. Suggestions to require all references to
  disappear at cancellation were narrowed: a fenced completion token and declared
  operation-owned buffers/handles can remain until completion or drain, with
  their retention accounted for.
- **Split:** the first pass differed on how much static enforcement must precede
  an exploratory interpreter. The revision permits labelled dynamic exploration
  while requiring a supported static region-escape check before JS emission and
  substantiation of all static claims before adoption. No second-pass disagreement
  requires choosing a universal collector now; defaults and costs remain unknown.
- **Deferred:** general policy polymorphism, exact syntax, the full cycle
  collector, optimization backends, and comprehensive concurrency semantics.
- **Next:** run the bounded M0/M1 experiment when implementation is assigned.
  The final text incorporates the second-pass advice and has not received a
  third review. No reviewer or agent has ratified any LLP.

## Rechecked primary evidence

[observed] These checks support corrections used in the revision; the original
entries retain the fuller historical bibliography and its limitations.

| Source | What was checked and how it constrains the plan |
|---|---|
| [Rust undefined behavior](https://doc.rust-lang.org/reference/behavior-considered-undefined.html), [FFI](https://doc.rust-lang.org/nomicon/ffi.html) | Foreign pointers/callbacks require validity and lifetime obligations; a type declaration alone is insufficient |
| [TypeScript compatibility](https://www.typescriptlang.org/docs/handbook/type-compatibility.html) | Intentional unsoundness means declarations are not input validators |
| [ProtoJSON](https://protobuf.dev/programming-guides/json/), [JSON Schema validation](https://json-schema.org/draft/2020-12/json-schema-validation), [JCS](https://www.rfc-editor.org/rfc/rfc8785) | Numeric/wire representations, partial validation, evolution and canonicalization need explicit policy |
| [Clang C++ modules](https://clang.llvm.org/docs/StandardCPlusPlusModules.html) | Modern C++ defines module interface units; the earlier absolute claim was wrong |
| [Hylo spec](https://github.com/hylo-lang/specification/blob/main/spec.md), [Koka book](https://koka-lang.github.io/koka/doc/book.html) | Restricted projections retain lifetime rules; effectful higher-order functions and managed data are concrete prior art |
| [VeruSAGE](https://www.microsoft.com/en-us/research/publication/verusage-a-study-of-agent-based-verification-for-rust-systems/) | Results are specific proof tasks/settings, not a Laser-wide automation rate |
| [Cedar/Lean](https://aws.amazon.com/blogs/opensource/lean-into-verified-software-development/), [Lean axioms](https://lean-lang.org/doc/reference/latest/Axioms/) | Separate executable model, differential testing, and explicit trust assumptions |
| [Bun draft AOT PR](https://github.com/oven-sh/bun/pull/45631), [TS native port](https://devblogs.microsoft.com/typescript/typescript-native-port/) | Incumbent tooling is evolving; distinguish proposals and measured native-port examples from available controls |
| [WGSL](https://www.w3.org/TR/WGSL/), [Jasmin constant time](https://jasmin-lang.readthedocs.io/en/latest/tools/ct.html), [Vitis HLS restrictions](https://docs.amd.com/r/en-US/ug1399-vitis-hls/Unsupported-C/C-Constructs) | GPU legality, leakage properties and hardware synthesis each impose additional contracts |

## Open questions

[inferred] Which small set of legal sharing/storage combinations is usable for
all three products? Can region promotion and async resource ownership stay simple
without hiding copies or retaining entire graphs? Which safety properties can
the first checker substantiate? Can one portable model preserve actual product
behavior at acceptable native and browser costs? These questions determine
whether to widen Laser. They are answered by the workload experiment, not by
adding another collection of language features to the plan.
