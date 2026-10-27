# S6 surface interface, stage 1

[inferred] Handoff from lane `sc-s6surf`, following the orchestrator's brief.
The meanings and source terms below are frozen for the helper and `scan_line`
lanes. This note does not promote the Draft language design or claim the
remaining refinements are proved.

Use `S6.SurfaceProgram` for `S6.Pilot.fullProgram` (18 functions),
`fullLayouts` (u8, Token, Refusal, Level), and the five declaration terms.
`SurfaceTerms` retains the original pilot names/programs so the four existing
headline statements remain byte-identical. The other term files are
`SurfaceTermsScan`, `SurfaceTermsNumber`, and `SurfaceTermsLexer`.

Every new headline is named `S6.Pilot.<source_name>_refines_surface`.
Use this exact quantifier/conclusion pattern, specializing `entry`, `domain`,
`sourceFlow`, and `returnValues` to the function's inherited S3 entry contract:

```lean
-- a : EntryInput, c : Config, args : the helper's actual parameters.
-- fn is the frozen IR definition in the table below.
theorem <source_name>_refines_surface
    (a : EntryInput) (c : Config) (args ...) (fuel : Nat)
    (ready : FrameReady fn c)
    (domain : <existing S3 helper entry predicates and parameter Inputs>)
    (callers : c.callers = []) (values : List Value)
    (normal : (run lexerS3 fuel {c with todo := .stmt fn.body :: c.todo}).outcome =
      .returned values) :
    ∃ result final,
      Surface.Exec fullLayouts fullProgram surfaceFn.body
        (entry a c.state args) (sourceFlow result) final ∧
      values = returnValues result ∧
      (run lexerS3 fuel {c with todo := .stmt fn.body :: c.todo}).config.state.mem =
        final.heap.mem ∧
      (run lexerS3 fuel {c with todo := .stmt fn.body :: c.todo}).config.state.initialized =
        final.heap.initialized ∧
      <every scalar/record inout root agrees, when present>
```

[inferred] The displayed `args ...` and angle brackets are schema placeholders,
not new assumptions or Lean declarations. Split the entry conjunction into
named hypotheses as in the four existing headlines. Do not assume source
completion, a search-fuel bound, or memory equality. Retain a stronger internal
joint theorem with arbitrary caller stacks and `Checked` segments for later
composition. The public normal-completion headline uses `checked_return_run`
and `completed_unique`. Buffer agreement is equality of the entire memory and
initialized predicate, including unused slots and padding.

| Source name | Surface term | Frozen IR definition | Source body result |
|---|---|---|---|
| letter | `letter` | `LaserFragment.fn_939` | returned bool |
| digit | `digit` | `LaserFragment.fn_940` | returned bool |
| hex | `hexFn` | `LaserFragment.fn_941` | returned bool |
| space | `spaceFn` | `LaserFragment.fn_942` | returned bool |
| word | `word` | `LaserFragment.fn_943` | returned bool |
| at | `atFn` | `LaserFragment.fn_944` | returned u8 |
| ident_end | `identEnd` | `LaserFragment.fn_945` | returned size; already proved |
| frame | `frame` | `LaserFragment.fn_946` | normal; already proved |
| template_end | `templateEnd` | `LaserFragment.fn_947` | returned Option<size>; already proved |
| declaration | `declaration` | `LaserFragment.fn_948` | returned bool |
| vendor_end | `vendorEnd` | `LaserFragment.fn_949` | returned size |
| trimmed_end | `trimmedEnd` | `LaserFragment.fn_950` | returned size |
| punct | `punct` | `LaserFragment.fn_951` | returned u32 |
| emit | `emit` | `LaserFragment.fn_933` | normal, State inout; already proved |
| scan_line | `scanLine` | `LaserFragment.fn_934` | returned u32, State and bad_col inouts |
| lex_spans | `lexSpans` | `LaserFragment.fn_935` | returned LexOut |
| threshold_digit | `thresholdDigit` | `LaserFragment.fn_937` | returned u8 |
| number_overflows | `numberOverflows` | `LaserFragment.fn_938` | returned bool |

[inferred] Scalar results use `.scalar kind (.bits width value)` in source
`Flow.returned` and `[.bits width value]` in IR. Bool results use `.bool` on
both sides. `optionSizeValues` gives the Option<size> tag/payload. Normal unit
bodies agree with IR `[]`. `LexOut` agrees fieldwise in declaration order:
`ntok`, `nref`, `consumed`. For `scan_line`, compare all eight State fields and
the u32 `bad_col`, also on any separately proved trap path.

Use these generic call/control interfaces:

- `CallReady`, `runUntil`, `atCallEntry`, `callBodyEntry`, and
  `prepare_call_sound` certify only the ordered argument prefix. They include
  scalar/record and buffer reservations and any nested argument effects.
- `call_statement` / `Exec.invokeRootsReturn` compose an already proved unit
  helper body; `call_binding`, `Exec.letMutCall`, and `Exec.setLocalCall`
  compose a returning helper. `copyOut`, `copy_out_heap`, and
  `copy_out_effect` preserve every shared byte/init bit and update all root
  values. `Exec.invoke` remains available for the original buffer-only calls.
- `exec_append`, `replay_loop`, `Resume`, and the four Flow constructors carry
  effects through loops, returns, breaks, and continues.
  `Exec.eraseLoopAnnotations` is the inverse of the inherited annotation-erasure
  wrapper; use it instead of inverting an arbitrary `Exec` derivation.
- `conditional_selected`, `option_size_unwrap`, `option_size_is_none`, and the
  existing scalar/store/address lemmas handle their individual constructs.
  Natural-number arithmetic lemmas now require `Unsigned kind`; use
  `signedBinary`, `Val.asInt`, and `checkedInt` for i64 facts.
- `MachineSteps` is finite, fuel-free source execution. `runMachine_sound`,
  `execute_sound`, and `execute_traps` turn successful searches into kernel
  witnesses. Concrete search bounds are evidence, never a universal premise.

[inferred] Programs/layouts in a reused source theorem must match the call
site. For example, `frame_source_completion` is already polymorphic in the
source program, while the original template theorem uses `templateProgram`
and the original emit theorem uses `predicates`. Add proof adapters in the
new lane files for the complete environment; do not silently substitute a
program or layout list. This is proof composition work, not permission to
change the frozen semantics or existing headline statements.

Add helper proofs under `S6/Helpers/` and scan-line proofs under
`S6/ScanLine/`, using namespace `S6.Pilot`. Keep lane-local import/axiom barrels
such as `S6/HelperAxioms.lean` and `S6/ScanLineAxioms.lean`; the orchestrator can
join their imports. Do not concurrently edit `SurfaceSyntax`, `SurfaceRuntime`,
`SurfaceMachine`, `SurfaceEval`, `SurfaceFlow`, `SurfaceExecute`,
`SurfaceProgram`, any `SurfaceTerms*` file, or `check_source.py`. Additional
lemmas and adapters may live in new files without changing these definitions.
