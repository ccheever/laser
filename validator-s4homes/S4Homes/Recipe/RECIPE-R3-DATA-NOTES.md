# Recipe R3 data: closed

[observed] Lane sc-s4qdata transports the proved nozeroWide row from
`S4Homes/R3/Data.lean` and `R3/Data/` into `Recipe/Data.lean` and
`Recipe/Data/`. The exact exported statement is:

```lean
theorem Recipe.data_steps (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Recipe.Static atomicWide p candidate image) (homes : HomeLaws)
    (expressions : Recipe.ExpressionCorrect atomicWide p image) : R3.DataSteps p image
```

[observed] Assignment, scalar load and scalar store are closed. No extra
syntax or execution hypothesis remains. ExpressionCorrect is the existing
premise required by RECIPE-SPLIT.md, owned by the expression lane. This result
discharges the data field; it does not close the other recipe rows or prove
unconditional refinement of the atomic image.

## Assembly change

[inferred] Import `S4Homes.Recipe.Data` in the assembling module. When
constructing `Recipe.Rows atomicWide p candidate image`, use this exact field:

```lean
  data := (Recipe.data_steps p candidate image
    (Recipe.static_of_compile atomicWide p candidate image compiled) home_laws)
```

[observed] The expression was checked against the actual `Rows.data` type.
For the concrete lexer, the corresponding checked expression is:

```lean
Recipe.data_steps lexerS3 lexerAllocation Recipe.lexerImage
  (Recipe.static_of_compile atomicWide lexerS3 lexerAllocation Recipe.lexerImage
    Recipe.lexer_compiles) home_laws
```

[observed] No shared assembly file was edited. Interface requests: none.
The orchestrator supplies this field when integrating the row lanes.

## Transport and governing context

[observed] Foundation is empty; LLP 0000 and LLP 0002.003 are Draft/current.
Scope is R3 data only. Governing constraints are LLP 0002.003
§11.5 (frozen specification and proof budget), §11.7 (preserve the S3 closure),
§11.8 (reuse the lowering layers), SEARCH.md, LOWERING.md and RECIPE-SPLIT.md.
The llp-orient and style skills were read and applied. Documentation hand-off:
none; no design or specification change is proposed.

[observed] The port reuses source/access inversion, the scalar and memory
lemmas, eight-byte first writes, ancestor-alias preservation, initialization
monotonicity, suspended-register framing, source-tree uniqueness, and complete
continuation proofs. `HomeSyntax.atomic_writeHome_recipe` explicitly applies
`Recipe.Transport.writeHome_options`, then the proved `R3.writeHome_recipe`.
The stream is an alias of the incumbent Stream. Unchanged writer primitives,
reference-scope primitives, memory, home-write and address-code leaves are
imported/exported directly. No arithmetic or operand semantics is reproved.

[observed] The syntax ports replace the old expression/statement/function
builders with their recipe counterparts and extract actual resolved slices
from successful atomicWide compilation. `BinarySyntax.binary_factor` checks
the actual emitter equation once and shares the already proved binaryAction.
Its separate operand and suffix writer laws keep the recursive output,
metadata and label-scope proofs bounded.

[inferred] Choices beyond the brief: use a separate `Recipe.Data` namespace
and module layout parallel to the proved row; specialize the public row to
atomicWide; alias the incumbent stream and unaffected leaves; factor binary
syntax after broad tactic expansion exhausted the heartbeat budget. These
are lane choices, not human ratifications. No new relation or compiler policy
was introduced.

## Files

[observed] Added `Recipe/Data.lean`, 62 Lean modules below, and this note.
No tracked existing file changed. The Lean additions total 6,026 lines;
maximum file length is 207 lines.

[observed] All following names are under `S4Homes/Recipe/Data/`, with `.lean`
extensions:

- Access, Address, AddressCode, AddressSyntax, Allocation, Assignment,
  BinarySyntax, Branch, Buffer, Build.
- CellAddress, CellUpdate, CellWrite, ConditionalContinuation, Contains,
  Context, Continuation, ContinuationBuild, ControlBuild, ControlRoute.
- DataMetadata, Embedded, EndNode, Entry, ExpressionSlice, ExpressionTrace,
  FieldLoad, FieldStore, FunctionContext, FunctionContinuation,
  FunctionExtraction, FunctionNodes, GlobalNodes.
- Home, HomeGeometry, HomeSyntax, HomeWrite, Load, LoadShape, LoopContinuation,
  Memory, MemoryFrame, Metadata, NodeKeys, Ownership, PublicRelation,
  RegisterWrite, Resolver, Scratch, Shape, Spill, StatementExtraction, Steps,
  Store, StoreShape, Stream, Substatements, Support, Syntax, Temporary, Trace,
  WriteExecution.

## Verification

[observed] Every Lake/Lean invocation ran in the foreground with
LEAN_NUM_THREADS=1. The temporary serial driver invokes
`lake --log-level=error build MODULE` in dependency order, one new module at
a time. Logs are `/tmp/sc-s4qdata-build.log`; owned PIDs, results and sampled
RSS are `/tmp/sc-s4qdata-memory.jsonl`. Nothing was detached or cleaned.

| Command | Result |
| --- | --- |
| `python3 /tmp/sc-s4qdata-build.py S4Homes.Recipe.Data` (serial per-module `lake build`) | 63/63 modules pass; final row 1,424 jobs |
| Targeted driver builds of `S4Homes.Recipe.Data.Build`, `.BinarySyntax`, and the Build/Metadata/ExpressionTrace group | Pass after the bounded binary factorization and syntax corrections |
| `lake env lean /tmp/sc-s4qdata-audit.lean` in validator-s4homes | Pass: 614 declarations, 488 theorems; zero admissions, extra axioms or implementation overrides; generic assembly field and concrete lexer expression checked |
| `lake --log-level=error build` in validator-s4homes | Pass: 4,622 jobs; S4Homes.Axioms rebuilt successfully, exact zero-admission gate and literal pins retained |
| `lake --log-level=error build` in validator | Final result recorded below |
| `npm run check` | Pass: 22/22 cap regressions; issue formatting; 127 LLP docs, 2,812 refs in 4,698 files; zero errors/unchecked; 5.71 s |
| `python3 -I showcase/lexer/arm-d/check_literal.py` | Pass: unchanged S3 17,785 words / 71,140 bytes; SHA-256 af972a8a11b41b749a3e1d48ffbc914c55ba2e3758b9de1dc07544c9f3bee9f9 |
| Same checker with `--image s4homes` | Fails on 196 receipt source-hash differences: the committed receipt predates baseline recipe sources and the 63 new sources. No word/pin failure reported. Receipt untouched; orchestrator must regenerate after integration |
| `git diff --check`; frozen/S3/three compiler-file `git diff --exit-code`; Python new-source cap/whitespace assertions | Pass; all edits confined to new lane files |

[observed] The four data theorem axiom sets are exactly propext,
Classical.choice, Quot.sound. The nozeroWide headline has that same axiom set.
No source admission, new axiom, native_decide, kernel bypass or implementation
override was added. Held-out inputs, timings, images, frozen IR, S3 sources,
receipts, shared interfaces and package configuration were untouched.

[observed] Development corrections: initial Lake invocation used the repo
root and was rerun in validator-s4homes; broad binary tactics hit heartbeat
limits and were replaced with the shared suffix factorization; remaining
corrections were primitive exports, a private bind/if lemma, explicit configured
program reduction and action_sequence qualification. The temporary assembly
probe needed parentheses around its multiline field expression.

[observed] `ps` was denied by the sandbox. The driver instead samples owned
Lake descendants through libproc and interrupts any owned process over
40,000,000,000 bytes. No memory interruption occurred. Final peak and completion
timestamps are recorded below. No subagent, remote command, staging, commit,
stash, checkout/reset or push was used. npm inspects tracked files; the
orchestrator must add these files and rerun it.

## UTC milestones and remaining work

[observed] `date -u` start: **2026-10-26T01:50:10Z**. One-hour reassessment
would be 02:50:10Z; hard deadline is 03:50:10Z.

[observed] Milestones: binary factor and output writer law built by
02:02:55Z; recipe metadata law by 02:03:40Z; complete continuation by
02:05:09Z; exact expression slices by 02:06:16Z; assignment by 02:06:32Z;
load by 02:07:35Z; store by 02:07:36Z; **data row closed at 02:07:39Z**;
declaration audit and generic assembly typecheck complete by 02:09:17Z;
S4 default build complete at 02:10:31Z.

[observed] Open proof obligations in the assigned data row: none. Other rows
retain their existing expression and semantic hypotheses. The S4 deployment
receipt needs regeneration by the orchestrator after the source set is final;
this lane is restricted to recipe data modules. Neither the one-hour nor the
two-hour milestone was reached before proof completion.
