# LLP 0005: The two-product inventory and what it changes in the plan

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Sunfish, Pilot, Chandler, Interop
**Author:** Claude (Fable 5.1), requested by ccheever
**Date:** 2026-10-20
**Revision:** Codex, 2026-10-20 (Pacific), integrated-plan review follow-up; candidate semantics remain Draft.
**Related:** LLP 0000, LLP 0000.000, LLP 0001, LLP 0001.002, LLP 0001.003, LLP 0001.004, LLP 0002, LLP 0003.016, LLP 0003.017

## Summary

[confirmed] ccheever, 2026-10-20: "Replacing Rust and TypeScript in Exact2
and Snapback4 is a strong, concrete goal. It gives us real workloads,
measurable requirements, and a valuable outcome even without wider adoption."
This document checks the current plan against that goal and records what
the author would change.

[inferred] The goal is right and the plan's analysis of *kinds* of code is
right: application state, callbacks, cancellation, and codecs are the
semantic hinge, and the first experiment should be a stateful application
slice with incumbent controls. What the plan lacks is an analysis of *volume*.
Counted at the snapshots the corpus already cites, first-party Rust outnumbers
first-party TypeScript by roughly 50:1 in exact2 and 8:1 in snapback4, Swift
is a larger incumbent than TypeScript in exact2 and is not named in the goal,
and tests are about half of all Rust. A plan that treats the TypeScript tier as
"half the goal" and expects to port Rust one hand-written seam at a time does
not reach the finish line in [LLP 0001 §8.4](0001-fire-language-design.rfc.md#84-definition-of-success).

[inferred] Nine changes are recommended below. The largest is to design Laser
so that the products' actual Rust subset translates mechanically, with the
existing Rust, fixtures, difftests, and Lean models as oracles, and to test
that translation thesis in M0 alongside the application slice. The specs in
[LLP 0001.002](0001.002-fire-language.spec.md),
[LLP 0001.003](0001.003-fire-toolchain.spec.md), and
[LLP 0001.004](0001.004-fire-targets-interop-and-migration.spec.md) are
written under these recommendations and remain Draft until a human decides.

## Method

[observed] Counted with `git ls-files` plus `wc -l` on 2026-10-20 at
exact2 `814f12e7250af76f86d828c44b5c208cdd4ba292` and the Snapback
`snapback4/` subtree at `50ff0372eb14d45582934c95a32879ea9ae32d9a`, the
same snapshots as [LLP 0003.016](0003.016-exact2-contract.research.md#replacement-workloads)
and [LLP 0003.017](0003.017-snapback4-quarry.research.md#replacement-workloads).
Excluded: `vendor/`, `target/`, `node_modules/`, `.d.ts`, and exact2's embedded
`snapback4/` client subtree. Rust tests were separated by path (`tests/`,
`_tests.rs`, `test_` prefixes); in-file `#[cfg(test)]` modules remain counted as
source, so the source figures are upper bounds. No file carried a
generated-code marker; the many files at exactly 1,499 lines reflect the
products' own 1,500-line cap, not generation.

[inferred] Line counts measure migration volume, not difficulty or value. They
do not say which modules will be rewritten, retained, or retired; that
classification is M0 work. Numbers are rounded to the nearest thousand.

## Findings

### 1. Inventory

| exact2 (first-party, lines) | Source | Tests | Notes |
|---|---|---|---|
| Rust | 604k | 349k | host 170k (linux 90k, apple 33k, web 16k, web-js 10k, terminal 8k, render 7k); contract 89k; game 83k; runner 61k; kernel 55k; apps 32k; tamber 20k; gpu 10k; js 9k; motion 8k; data 8k; semantics 8k; canvas 8k |
| Swift | 214k | included | `host/apple` platform shell and ExactKit |
| JavaScript | 160k | mixed | `host/web` runtime and glue 73k; `scripts/` 59k; `game` 16k |
| TypeScript | 12k | mixed | `apps/*` data modules 6k; bench 2k; tools 2k; js 2k |
| Kotlin / Objective-C / C | 11k / 3k / 1k | | Android and Apple shells |
| Contract | 40k | | Product interface; stays |
| Lean | 28k | | Contract semantics, VM model, difftest |

| snapback4 (first-party, lines) | Source | Tests | Notes |
|---|---|---|---|
| Rust | 167k | 169k | core 65k; lang 46k; `snapback4` binary 38k; difftest 8k; device 8k; sim 2k; native 0.4k |
| TypeScript | 22k | 1k | `packages/snapback4/src` client SDK; Expo module 0.5k |
| JavaScript | 0 | 102k | `packages/snapback4/test` harness and fixtures |
| Quarry (`.q`) | 571 files | | Product interface; stays |
| Lean | 8k | | Core model, Hoare rules, security theorems |

[inferred] Across both products: about 770k lines of first-party Rust source
and 520k of Rust tests, against about 34k of TypeScript source. Swift alone is
six times all TypeScript. The exact2 web host runtime is hand-written
JavaScript, not TypeScript.

### 2. What the inventory changes

[inferred] **The migration is a Rust migration with a TypeScript appendix.**
The contested *semantic* question is still whether Laser can carry application
state and callbacks without a TypeScript tier; the panel was right to put that
first. But the *work* is 95 percent Rust-shaped: parsers, compilers, layout,
rendering, GPU, storage, interpreters, and their tests. Design weighting must
follow the work. Systems-profile ergonomics, foreign-library bindings, and a
mechanical Rust-to-Laser path are on the critical path; a comfortable
application tier is necessary but not sufficient.

[inferred] **Hand porting does not scale to this volume.** At 1.3M lines of
Rust and tests, "replace one seam at a time" is a method for the first dozen
modules, not a plan for the goal. Three routes exist and M0 should probe all
three on the same modules: mechanical translation with the Rust as oracle;
regeneration from the products' own LLP specs and fixtures, which is how much
of this code was written; and hand porting for the residue. The language must
be designed so the first two routes cover most modules, which constrains it
toward the Rust subset these codebases actually use: algebraic data types,
`Result`/`Option`/`?`, traits with bounded generics, `Vec`/`BTreeMap`/`HashMap`,
iterator chains, `Arc`-shared immutable images, serde-style derivations,
modules, and in-crate tests.

[inferred] **Three incumbents are unnamed.** Swift (214k), Kotlin (11k), and
Objective-C are the Apple and Android shells. The exact2 web runtime is 73k of
JavaScript. The goal should say whether platform shells are in scope; the
recommendation is that they are retained platform adapters with a counted
boundary, and that "TypeScript" reads as "TypeScript and first-party
JavaScript". Otherwise completion can be claimed with a third of exact2's
first-party code untouched, or denied because Laser never learned SwiftUI.

[inferred] **Tests are half the Rust.** Laser's test facility, its fixture
formats, and the translator's handling of tests are first-class migration
surfaces, not polish. Translating a module without its tests ports nothing
verifiable.

[inferred] **The oracles already exist.** Both products carry conformance
corpora, differential testers, stable diagnostic-code tables, and Lean models
written from specs rather than from the interpreters. A Laser module replacing
a Rust module can be validated by the product's existing fixtures and
difftests on day one. The verification plan in
[LLP 0002](0002-lean-verification.rfc.md) should treat Laser's own Lean model as
a *language* oracle and the products' models as the *product* oracles, rather
than planning a new product model in Laser.

[inferred] **The rendering and GPU stack is not a corner case.** `host`,
`gpu`, `canvas`, `motion`, `textflow`, `tamber`, and `game` total about 300k
lines of Rust over vendored wgpu, vello, parley, taffy, and rapier. "Replace
Rust" here means Laser does real graphics and systems programming against
foreign libraries, with layout control, SIMD, and unsafe bindings. Typed
intrinsics and binding ergonomics move from "later" to "required by M3";
structured assembly ([LLP 0001.001](0001.001-hand-tuned-variants.rfc.md))
remains later.

### 3. What the plan gets right

[inferred] Keep: one language for applications and systems; no permanent
TypeScript tier; Contract and Quarry as product interfaces; one safety model
with a few explicit storage policies and visible transitions; resources
accountable independently of any collector; the stateful first slice with a
shared trace oracle and incumbent controls; wire and storage preservation;
npm as distribution; evidence before backends, caches, and proof machinery;
and the honesty rules about what is checked, tested, or proved.

### 4. Recommended changes

[inferred] Each change names what it unblocks and what it displaces, as
[NOT-DOING](../rules/NOT-DOING.md) requires for scope movement. None is a
decision; ccheever decides.

1. **Design for translation; probe it in M0.** Add to M0 a translation probe
   on three real modules of different shapes: `crates/snapback4-core/src/key.rs`
   (bytes and ordering), `contract/syntax/src/lexer.rs` (spans, errors,
   recovery), and `crates/snapback4-core/src/meter.rs` (stateful accounting).
   Write each in candidate Laser by mechanical translation and by regeneration
   from its spec; run the existing Rust tests through an adapter. Record every
   construct the Rust uses that Laser lacks. Unblocks: a credible M5. Displaces:
   the implicit assumption that M3's systems test is a hand port.
2. **Name the incumbents.** Amend the goal text to "Rust and TypeScript/JavaScript";
   classify Swift, Kotlin, and Objective-C shells as retained platform adapters
   whose boundary is counted in §8.4; list retired components explicitly.
   Unblocks: an honest completion claim. Displaces: nothing.
3. **Reuse the products' oracles.** Make each slice's acceptance "passes the
   product's existing fixtures, difftest, and conformance corpus through an
   adapter" before any Laser-specific oracle. Re-scope LLP 0002 Use A to the
   language's own semantics. Unblocks: M3 with no new verification apparatus.
   Displaces: a Laser-side product model.
4. **Put systems ergonomics and bindings on the critical path.** M3 must
   include a foreign-library binding of real size (SQLite through
   `snapback4-device`, or one wgpu or vello surface), not only a codec behind
   a C ABI. Typed intrinsics and portable SIMD are required by M4, measured on
   `key.rs`, `json_codec.rs`, or a layout kernel. Unblocks: the 300k-line
   graphics stack. Displaces: the "later experiments" label on intrinsics.
5. **Run native beside JS at M2.** Keep the application slice first and keep
   JS emit at M2, but lower the same slice through a minimal C lowering in the
   same milestone so host garbage collection is never the first validator of
   lifetime rules. The Claude and Grok second-pass reviews asked for this.
   Unblocks: cross-target divergence visible before M3. Displaces: nothing;
   it is a bounded C lowering of the Pilot subset, not a backend program.
6. **Choose the Rust prior deliberately.** Surface syntax, naming, and module
   conventions follow Rust where Laser's semantics match, with TypeScript
   familiarity used at the JavaScript boundary. The Claude first-pass review
   asked for this choice after the inventory; the inventory answers it.
   Application ergonomics come from the memory policies and inference, not
   from a TypeScript-shaped surface. Unblocks: translation and agent priors
   on 95 percent of the work. Displaces: a surface designed for both priors.
7. **Pace M4 and M5 by verified translated volume.** Report lines translated,
   lines retained behind seams, lines retired, fixtures passing, and agent
   repair cost per module, per product, per month. Unblocks: a schedule
   anyone can check. Displaces: milestone completion by narrative.
8. **State a priority among the four goals in one line.** Suggested:
   preserved product behavior first; the agent loop second; the performance
   ceiling through the systems profile third; compile budgets as budgets.
   The Grok first-pass review noted the absence. Unblocks: resolving conflicts
   at M2 without a panel. Displaces: nothing.
9. **Recommend Rust as the compiler implementation language.** Both products,
   their agents, their Lean extraction pipeline (Charon/Aeneas), and their
   build infrastructure are Rust. Self-hosting is explicitly not part of the
   goal. This is a human choice under the rules; the recommendation is
   recorded, not taken.

### 5. Measurable product targets the plan can adopt now

[observed] exact2: dev-loop compile and bake of a saved file in 8 to 13 ms;
a TypeScript seam call at 1.2 to 41 µs against 0.04 to 5.5 µs native; the
Hermes engine adds 1.81 MB after first pixel; budgets of 30 s crate rebuild,
65 s blocking gate, 100 ms p50 cold start ([LLP 0003.016](0003.016-exact2-contract.research.md#findings)).
snapback4: web device Wasm at 2,370,874 B raw and 722,776 B gzip against a
diet target near 300,000 B gzip; 344 stable diagnostic codes with `why`
pages; 2,076 test functions in `snapback4-lang`; `check.sh` Lean build in
about 15 s ([LLP 0003.017](0003.017-snapback4-quarry.research.md#findings)).

[inferred] These are the budgets §8.3 asks to fix before comparison. The
snapback4 web device size is a concrete opportunity: a Laser core emitted to
JavaScript or to a smaller Wasm could meet a budget the Rust build currently
misses. It is also a falsifier if it cannot.

### 6. Risks to the goal itself

[inferred] Scale: 1.3M lines of Rust and tests is a multi-quarter program
even with a translator that handles most modules. Unsafe and binding-heavy
code (`host/linux/src/canvas/jni.rs`, `gpu`, Wasm bindings) resists mechanical
translation and may remain Rust longer than the application code does.
Platform shells are a hard boundary the goal cannot cross without a Swift and
Kotlin interop story nobody has proposed. The `game` tree (83k source) may be an
experiment to retire rather than port; classification decides. A translator
can also reproduce the incumbent's defects faithfully; the existing fixtures
catch regressions, not shared mistakes.

## Confidence

[inferred] High that the volume shape is right: the counts are reproducible
from the named commits and no generated code inflates them. Moderate that
translation is the right primary route; the M0 probe exists to test it.
Low on any schedule. No benchmark, translation, or consumer edit was performed.

## Open questions

[inferred] For ccheever: are platform shells in or out of the goal? Is the
exact2 web runtime JavaScript in scope? Should M0 include the translation
probe? Is Rust the compiler implementation language? Should `game` be
classified now? The specs under LLP 0001 assume yes to the probe, yes to the
JavaScript runtime, shells out, and leave the implementation language open.

## Addendum 2026-10-20: agent-only source and two performance obligations

[confirmed] ccheever, 2026-10-20, after asking what in the plan keeps Laser
from being maximally agent-friendly or maximally performant: "humans don't
need to read or review this code -- this is purely for agents." Any constraint
that served human readability or editability may be changed when it costs
agents tokens, repair turns, or context.

[observed] The integrated-plan revision supersedes the original amendment
description below where it prescribed formatter-written inference, compulsory
item files, automatic foreign-manifest reconciliation, unbounded elision, or
transfer safety from an outer sharing form. Current rules are in
[LLP 0001.002 §§3, 6, 11](0001.002-fire-language.spec.md#3-modules-packages-and-visibility)
and [LLP 0001.003 §§2, 4, 5](0001.003-fire-toolchain.spec.md#2-diagnostics-and-the-query-service).
The inventory and the historical rationale remain unchanged.

[inferred] Changes originally applied under that direction, with the specs as the
record: the goal text in [LLP 0000.000 §1](0000.000-fire-goals.principles.md#1-extremely-agent-native)
and the principles in [LLP 0001 Part 2](0001-fire-language-design.rfc.md#part-2-design-principles)
no longer ask for code humans can review; the portable profile defaults to
managed `object` declarations with `value` the systems default, to be beaten
by a `value`-default arm in M1 ([LLP 0001.002 §8.1](0001.002-fire-language.spec.md#81-sharing-discipline));
capabilities are provided lexically and recorded by the tool
([§9.2](0001.002-fire-language.spec.md#92-lexical-provision)); inferred
annotations are written back by `laser fmt` and never typed by the agent
([§3.1](0001.002-fire-language.spec.md#31-tool-owned-annotations)); every
construct has one spelling and naming conventions are gone ([§2](0001.002-fire-language.spec.md#2-lexical-structure));
items carry stable identities and live one per file so parallel agents never
collide ([§3.2](0001.002-fire-language.spec.md#32-stable-identities-and-layout));
structured output is the default and `laser query context` answers instead of
the agent reading ([LLP 0001.003 §2](0001.003-fire-toolchain.spec.md#2-diagnostics-and-the-query-service)).

[inferred] The one cost: the plan's backstop for foreign trust and `unsafe`
was a human reading the declaration. Those declarations now live in the
package manifest and audit report, where humans do look, with source as the
derived copy and `E_TRUST_MISMATCH` keeping them equal
([LLP 0001.004 §5](0001.004-fire-targets-interop-and-migration.spec.md#5-foreign-functions-and-the-c-abi)).

[inferred] Two further recommendations, numbered to continue §4:

10. **Check elision is a compiler obligation.** Always-on overflow and bounds
    traps are right, and they cap hot loops below Rust unless the compiler
    must remove every check it can prove unnecessary and report the residue
    ([LLP 0001.002 §6](0001.002-fire-language.spec.md#6-numeric-semantics)).
    Unblocks: C-level hot loops without relaxing semantics. Displaces: nothing.
11. **Specify threads by M3.** The plan deferred concurrency without a date,
    and the snapback4 server and exact2 hosts need it. Laser's three forms make
    the model simple: values move between threads, frozen data is shared,
    objects stay on their thread ([LLP 0001.002 §11.1](0001.002-fire-language.spec.md#111-threads)).
    Unblocks: multicore for the systems volume. Displaces: the "later" label
    on parallelism in [LLP 0001 §5.4](0001-fire-language-design.rfc.md#54-parallelism-including-gpus-an-honest-assessment).

[inferred] What agent-only source does **not** unlock: exotic syntax. Agents'
priors come from human code; exact2 paid 1.4 to 1.6 times the tokens for a
novel grammar, mostly in re-sent documentation, and Quarry won on hallucination
only because it is tiny. The surface stays Rust-shaped and pruned.

## Sources

- exact2 at `814f12e7250af76f86d828c44b5c208cdd4ba292`: `Cargo.toml` workspace members; `host/`, `contract/`, `game/`, `runner/`, `kernel/`, `apps/`, `gpu/`; `apps/realworld/app.ts`; `data/src/lib.rs`; `contract/syntax/src/lexer.rs`; `host/web/*.js`
- snapback4 at `50ff0372eb14d45582934c95a32879ea9ae32d9a`: `crates/*/Cargo.toml`; `crates/snapback4-core/src/{key,json_codec,meter,value}.rs`; `crates/snapback4-device/src/{ffi,web}.rs`; `packages/snapback4/src/client.ts`; `packages/snapback4/test/`; `lean/`
- [LLP 0001 Part 8](0001-fire-language-design.rfc.md#part-8-a-pragmatic-path); [LLP 0003 panel findings](0003-prior-art-lessons.research.md#panel-findings--2026-10-20); the three review artifacts under `llp/reviews/`
