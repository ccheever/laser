# i3-design report — 2026-10-21

## Scope and delivery

[observed] Read `.lane/common.md`, then `.lane/brief.md`. The requested
`.lane/addendum-pass2.md` is absent in this worktree; there was no addendum to
apply. Read LLP 0001.019 in full, including its amendment map and panel
dispositions, LLP 0007 P26–P31, `std/prelude.lsr`, the covering specifications,
and relevant portions of the second-iteration CLI/sema reports. Applied
`llp-orient`: foundation
is empty, the governing documents remain Draft in current, and implemented
behavior and the explicit lane assignment determine scope. Orientation
handoff: none.

[observed] Changes are confined to the four owned documents and this report.
No source, fixture, example, LLP 0007, LLP 0001.019, shared representation, or
prelude was changed. No agents, other machines, branches, stashes, or pushes
were used. Existing headings and explicit anchors were preserved. Added
`95-interface-summary` for the new language §9.5. All four Revision lines
were updated; every document retains Draft status and its existing authorship.

[observed] Initial commit: `4fb3bd0` (`docs: apply composition RFC to language
and interop drafts`). This report is included in the final commit alongside
the v0 amendments and final consistency corrections.

## Amendment coverage

[observed] Every amendment requested by the brief and RFC §7 has a placement.
None was left unplaced. File numbers below identify the owned paths:

| File | Path |
|---|---|
| 0001.002 | `llp/0001.002-fire-language.spec.md` |
| 0001.018 | `llp/0001.018-laser-v0-implementation.spec.md` |
| 0001.004 | `llp/0001.004-fire-targets-interop-and-migration.spec.md` |
| 0001.005 | `llp/0001.005-generated-rust-shims.rfc.md` |

[observed] Amended passages are marked `[inferred]` and cite the RFC section
with “panel pass 1, 2026-10-21” at its first use in the section. Table rows
are covered by their section's provenance paragraph; changed v0 cells also
carry the marker. The following is the full placement map, including small
consistency changes needed by the named amendments.

| File | Section | Amendment | RFC source |
|---|---|---|---|
| 0001.002 | §4.2 | Projection selection/rename/nesting, nominal identity, generated `From`, field evolution | §3 |
| 0001.002 | §4.2 | Selected-field patches, generated `apply`/schema, whole-list replacement | §3 |
| 0001.002 | §4.5 | `@p` result clause and scoped result alternative | §1 |
| 0001.002 | §4.5 | Distinguish default object access from `read` | §2 |
| 0001.002 | §4.5 | Function-type `uses`, unbounded omission, `E_CAPTURE_AUTHORITY`, both repairs | §4 |
| 0001.002 | §4.6 | `From` in fixed derivation set, distinct payload conversions and ambiguity | §3 |
| 0001.002 | §4.6 | Inspectable ordinary generation, linear work, trait-constructor cross-reference | §§3–4 |
| 0001.002 | §8.2 | Fourth parameter-mode row for `read` | §2 |
| 0001.002 | §8.2 | Call loan ends at return; view reservation survives return and queued notifications | §1 |
| 0001.002 | §8.3 | Single storage origin, handle-crossing rejection, view-owned reservations | §1 |
| 0001.002 | §8.3 | Direct scoped `Parts @p` lending with existing overlap protocol | §1 |
| 0001.002 | §8.3 | Read propagation, escape/write restrictions, clone, two-direction reservations, limited guarantee and purity | §2 |
| 0001.002 | §8.3 | Add `@p` to stored-reference replacement forms, retain frozen backing/range alternative | §1 |
| 0001.002 | §8.4 | Remove stale claim that `@r` is the only lifetime-like result form | §1 |
| 0001.002 | §8.5 | Instance-boundary column, recursive eligibility, broker-id capability transfer | §5 |
| 0001.002 | §8.6 | “Lend a result” transition, no payload copy, last-use reservation | §1 |
| 0001.002 | §9.4 | Declaration-only transitive footprint; opaque attenuation and ceiling remain unestablished | §4 |
| 0001.002 | New §9.5 | Seven facets, including transitive requirements and trusted assumptions | §4 |
| 0001.002 | New §9.5 | Capture containment, substitution, returned callbacks, heterogeneous unions, unknown propagation | §4 |
| 0001.002 | New §9.5 | `Trait.of` with method plus receiver authority | §4 |
| 0001.002 | New §9.5 | Operational `todo` completeness, conditional summary hashing, separate optimization/evidence dependencies | §4 |
| 0001.002 | §10 | Child instance, transitive `recoverable`, broker retirement, abandoned obligations, restart and costs | §5 |
| 0001.002 | §13 | Patch omission/value/null mapping and declared unknown-field policy | §3 |
| 0001.002 | Open questions | Remove stale single-`@r` description; keep new choices reversible | §§1–4 |
| 0001.018 | Summary | RFC sequence versus authorized P26–P31 Pilot scope exception | §7 |
| 0001.018 | §2 decision 5 | `@p` pre-registered and classification-gated like decision 7 | §1 |
| 0001.018 | §2 decision 13 | Generated trait function record, retained receiver authority | §4 |
| 0001.018 | §2 decision 14 | `From` joins fixed derivable set | §3 |
| 0001.018 | §2 decision 16 | Generated patches preserve unchanged/set/clear with two variants | §3 |
| 0001.018 | §2 decision 17 | Generated nominal forms, existing threshold, structural comparison arm, no rows | §3 |
| 0001.018 | §2 decision 28 | Pre-registered child instance, native subprocess and Pilot scope | §5 |
| 0001.018 | §3.2 | Two declaration forms, P28 record restrictions and rename/nested-projection resolution | §3 |
| 0001.018 | §3.4 | Private inference/public `read self` declaration rule | §2 |
| 0001.018 | §3.4 | Public `uses`, receiver-aware trait constructor, query facets and P29 limitations | §4 |
| 0001.018 | §3.4 | Prelude `From`, enum ambiguity, P28's derived-only `?` conversion | §3 |
| 0001.018 | §3.5 | Static `E_READ_WRITE`, `E_READ_ESCAPE`, `E_VIEW_ORIGIN` rows and view-return exception | §§1–2 |
| 0001.018 | §3.5 | First-touch/read and result-exposure reservation acquisition points, lifetimes, clone and scope rules | §§1–2 |
| 0001.018 | §3.7 | Replace blanket capture-calculus deferral with implemented-scope versus unresolved attenuation distinction | §4 |
| 0001.018 | §3.8 | Child signatures, function items, frozen/handle-free messages, own World/thread, broker, fault/restart/trace | §5 |
| 0001.018 | §3.11 | Patch exception to ordinary tagged `Option`, P28 unknown-member failure | §3 |
| 0001.018 | §3.12 | Reverse shim at v0.2 after decision 37; guards and cleanup policies | §6 |
| 0001.018 | §3.12 | Forward contract/lease/lifecycle test design, per-version inputs, no tooling this iteration | §6 |
| 0001.018 | §4.3 | Interface query and presentation-only canonical hash | §4 |
| 0001.018 | §4.6 | Hash key only after completeness; P29's initial three-package test is insufficient for the full gate | §4 |
| 0001.018 | §6 | RFC `Bytes` mapped to P27 `bytes`, retained `Slice`, owned-buffer `Cursor` | §1 |
| 0001.018 | §6 | Patch omission/null/unknown-member mapping | §3 |
| 0001.018 | §6 | Supervision from last good init, restart/escalation, instance resource | §5 |
| 0001.018 | §7.0 | `@p` and retained slices in classification; copy/retention accounting | §1 |
| 0001.018 | §7.1 | Data module uses explicit response projections/patches; field-evolution comparison | §3 |
| 0001.018 | §7.2 | All six `@p` storage/await/origin/alias/return-queue fixtures | §1 |
| 0001.018 | §7.2 | All five read alias/reentry/helper/exclusive-callback/clone fixtures | §2 |
| 0001.018 | §7.2 | Child boundary refusal, partial mutation with pending read, retirement, parent survival and restart | §5 |
| 0001.018 | §9 | Isolation row points to §3.8; arena eligibility remains conditional | §5 |
| 0001.018 | §9 | Reverse shim pulled to v0.2; forward contract work stays conditional/v1 | §6 |
| 0001.004 | §1.1 | Per-target child mechanisms, subprocess first, arena eligibility and surviving broker | §5 |
| 0001.004 | §5 | Per-version contract vocabulary as existing per-function declarations; lifecycle tests and lease ownership | §6 |
| 0001.005 | D.2 | Contract file and supplied lifecycle fixtures as inputs | §6 |
| 0001.005 | D.2 | Generated boundary tests, post-retirement checks, leases, scoped evidence | §6 |
| 0001.005 | D.6 | v0.2 reverse-shim pull, dynamic reservation guard, explicit refusing/async cleanup | §6 |

## Choices and remaining questions

[inferred] The new interface subsection spells out conservative containment
where RFC §4 requires rules but does not provide a calculus: known capture
sets must fit an explicit bound; unknown fails finite containment; generic
substitution preserves footprints; returned closures include retained callback
authority; records/enums union all alternatives; unknown propagates. Recursive
types take a declaration-only transitive closure. Public dependencies must be
expressible through existing generic types or an explicit result bound; this
lane adds no authority-variable syntax, implicit widening, or service
attenuation proof. These Draft rules are reviewable design, not a claim that
the checker implements a complete calculus.

[inferred] Other editorial choices: place the seven facets at language §9.5;
clarify that patch null fails a non-optional schema without changing ordinary
tagged `Option`; make the instance-boundary table recursive so containing an
object cannot evade the rule; treat resource handles as unable to export an
owner across that boundary. Revise decision 16's reversal wording to ask for
a state nesting cannot represent, because `Unchanged`/`Set(None)`/`Set(Some)`
already express three states. That clarification follows RFC §3 rather than
adding a third variant. No additional source syntax or diagnostic was invented.

[observed] P26–P31 already decide the implementation narrowings; the v0 spec
records them without imposing them on the language draft: no scoped result
aggregates, existing `bytes` spelling, value/frozen shaping, derived-only error
conversion, fixed non-generic trait methods, restricted requirement facets,
informational hashes, three initial completeness packages, function-item child
entries, handle-free frozen messages, separate Pilot Worlds/host threads,
broker-rebuilt capabilities, and no Rust tooling. Native and JS isolation are
future work; host threading inside Pilot is not Laser shared-memory threading.

[observed] Unresolved discrepancies and integration questions were not
silently settled:

| Sources | Discrepancy | Treatment / remaining decision |
|---|---|---|
| Language §8.3; v0 §3.2 | Language still describes `#[noescape]`; v0 explicitly replaces that spelling with default borrowed / `own` callback modes | Preserve the existing language text; this RFC does not choose a global spelling reconciliation. No second spelling was added to v0 |
| RFC §5 boundary and mechanism paragraphs | Native frozen-message copying is dated v1 in one paragraph, while the subprocess mechanism is v0.2 | Describe native copying as initial behavior without inventing a sharing guarantee; P30 Pilot deep-copy semantics are explicit. Confirm the native copy milestone before implementation |
| RFC §4 falsifier; v0 §7.1; P29 | The RFC lists subscription/collection-transform/async-service/borrowed-parser API shapes; v0 names four product slices; P29 initially tests three packages | Require full four-slice completeness with those API shapes before a hash can key checks; initial P29 checks remain presentation evidence only. Integration must supply the missing coverage |
| Targets §5.1; v0 decision 37; shim D.6 | The sole C-ABI contract coexists with a Rust-emitter experiment in which incumbent tests call the emitted module directly | Preserve decision 37 and the RFC's emitted-public-surface/bridge alternatives; do not declare a second stable Rust ABI. The emitter measurement must settle the concrete wrapper surface |
| Language §9.5; RFC §4 and panel deferred list | Generic authority dependencies and eligible trait shapes are required, but no general authority-variable spelling is chosen | Conservative containment is specified; no new polymorphic syntax or complete capture-calculus claim. P29 supplies only its restricted constructor |

## Missing work and integration

[observed] This is a documentation lane. It implements no diagnostics, runtime
features, compiler representation, fixtures, examples, native isolation, cache,
or Rust generator. The amendment text states requirements and assignment scope,
not successful execution of the new falsifiers. No `// LANE-STUB` was needed
because no code was edited.

[observed] Despite the common brief saying it was already extended, this
checkout's `std/prelude.lsr` has no `bytes.view`, `Slice`, `Cursor`, `From`,
`Instance`, or `Fault` declarations. Its parsed/mirrored prelude tests still
pass against the previous contract. Integration must bring the intended new
prelude and the implementation lanes together; this lane did not change any
signature or claim that those APIs are present locally.

[observed] Shared-interface changes: none to `laser-core`, `ast.rs`,
`tables.rs`, `types.rs`, or `std/prelude.lsr`. The report's amendment map
provides the design references for the other lanes. No change to LLP 0007 or
LLP 0001.019 was made.

[inferred] The RFC should record the implementation authorization already
quoted in LLP 0007's Third iteration section (ccheever, 2026-10-21), the
P26–P31 Pilot scope and its differences from the original schedule, and actual
lane/verification provenance after integration. It should also resolve the
copy milestone and retain the panel's deferred questions. This lane's work
does not authorize adding an implementer claim, fabricating reviews, or
promoting the RFC; its owner can add accurate assignment metadata separately.

## Diagnostic inventory

[observed] No diagnostic is emitted by this documentation-only change and no
new code was invented. The amendments specify these RFC codes:
`E_READ_WRITE`, `E_READ_ESCAPE`, `E_VIEW_ORIGIN`, `E_CAPTURE_AUTHORITY`,
`E_AMBIGUOUS_FROM`, `E_OBJECT_ACROSS_INSTANCE`, `E_CONTRACT_VIOLATED`.
Added or rewritten passages also reference the existing codes
`E_ACCESS_CONFLICT`, `E_OBJECT_IN_FROZEN`, `E_REGION_ESCAPE`,
`E_RESOURCE_IN_REGION`, `E_RESOURCE_UNCLOSED`, `E_STACK_OVERFLOW`,
`E_THREAD_AFFINITY`, `E_UNRESOLVED_NAME`, `E_VIEW_ACROSS_AWAIT`, and
`E_VIEW_STORED`. Existing closure-capture and iterator-conflict rules remain
in force. The common brief names `W_READ_REDUNDANT`; P26 requires canonical
default formatting for handle-free reads but specifies no warning policy.
This lane neither emits nor invents a policy for that warning.

## Verification

[observed] Required validation commands pass:

```sh
cargo fmt --all -- --check
cargo build --workspace
cargo test --workspace
npm run check
git diff --check
```

[observed] There is no owned crate in this lane, so the workspace test suite
was run in place of a nonexistent lane-specific crate. Before the initial
commit the build and all workspace tests passed; the repository gate passed
22 caps regression tests, issue formatting, and LLP validation (121 documents,
271 refs, zero errors/unchecked refs). The gate reports the existing empty
foundation overlay notice and passes. No new tests or checks were added.

[observed] Final workspace test result: **405 passed, 0 failed, 1 ignored**;
the ignored test is the existing manual performance measurement. The final
workspace build and Rust formatting check pass. The repository gate passes
with the amended documents staged, including all 22 caps regression tests
and zero LLP errors or unchecked references. `REPORT.md` is ignored by the
lane setup, so it is explicitly force-added to satisfy the requested final
commit without changing ignore rules.

[observed] A separate read-only comparison against the starting commit
verified that every original heading and explicit anchor remains in all four
files and that all four statuses remain Draft. Final validation is recorded
with the handoff commit.
