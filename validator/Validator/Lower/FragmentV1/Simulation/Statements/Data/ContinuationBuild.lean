import Validator.Lower.FragmentV1.Simulation.Statements.Data.Embedded
import Validator.Lower.FragmentV1.Simulation.Statements.Split

/-!
[inferred] Structural builder inversions recover the end-label corridors
used by data statements, including jumps over an unchosen conditional arm.
-- @ref LLP 0002.003#34-producers — retain exact whole-tail destinations through enclosing lowering contexts.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements.Data
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

theorem Embedded.end_then_mark {stream : Stream image} {ctx : Context} {path : List Nat}
    {exits : Exits} {continuation : ControlPoint} {stmt : Stmt} {input output final : BuildState}
    (run : (Certificate.statement ctx path exits continuation stmt).run input = .ok ((), output))
    (label : Label) (marked : final = {output with items := .label label :: output.items})
    (embedded : Embedded stream final) :
    stream.labels.get? (labelAt (input.fresh+1)) = stream.labels.get? label := by
  obtain ⟨core, _, outputEq⟩ := statement_end run
  apply embedded.consecutive _ label core.items.reverse []
  simp only [marked, outputEq, List.reverse_cons, List.append_assoc, List.singleton_append]

theorem Embedded.end_then_statement {stream : Stream image} {ctx : Context}
    {firstPath secondPath : List Nat} {firstExits secondExits : Exits}
    {firstCont secondCont : ControlPoint} {first second : Stmt} {input middle output : BuildState}
    (firstRun : (Certificate.statement ctx firstPath firstExits firstCont first).run input = .ok ((), middle))
    (secondRun : (Certificate.statement ctx secondPath secondExits secondCont second).run middle = .ok ((), output))
    (embedded : Embedded stream output) :
    stream.labels.get? (labelAt (input.fresh+1)) = stream.labels.get? (labelAt middle.fresh) := by
  obtain ⟨core, _, middleEq⟩ := statement_end firstRun
  obtain ⟨_, trailing, shape⟩ := statement_root secondRun
  apply embedded.next _ _ core.items
    (by rw [middleEq]) ⟨trailing, shape⟩

theorem Embedded.jump_after_end {stream : Stream image} {fn : Function} {tail : List ControlPoint}
    {state : BuildState} (embedded : Embedded stream state) (first second : Label) (rest : List Item)
    (shape : state.items = .branch false second :: .label first :: rest)
    (target : TargetAt stream fn tail second) : TargetAt stream fn tail first := by
  obtain ⟨before, after, items⟩ := embedded.items
  apply TargetAt.jump first second (before++rest.reverse) after
  · simp only [items, shape, List.reverse_cons, List.append_assoc, List.cons_append, List.nil_append]
  · exact target

def Resumption (stream : Stream image) (fn : Function) (source : ControlContext.Node) : Prop :=
  ∃ symbolic ∈ stream.symbolic.nodes, symbolic.function = fn.name ∧ symbolic.path = source.path ∧
    symbolic.source = source.source ∧ TargetAt stream fn source.tail symbolic.endLabel

theorem sequence_resumptions {stream : Stream image} {ctx : Context} {path : List Nat}
    {tail : List ControlPoint} {exits : Exits} {continuation : ControlPoint} {first second : Stmt}
    {input output : BuildState}
    (firstIH : ∀ {path tail exits continuation input output},
      (Certificate.statement ctx path exits continuation first).run input = .ok ((), output) →
      Embedded stream output →
      (∀ source ∈ ControlContext.statement path tail first, source ∈ ControlContext.function ctx.fn) →
      TargetAt stream ctx.fn tail (labelAt (input.fresh+1)) →
      ∀ source ∈ ControlContext.statement path tail first, ∀ stmt,
        source.source = .statement stmt → DataStatement stmt → Resumption stream ctx.fn source)
    (secondIH : ∀ {path tail exits continuation input output},
      (Certificate.statement ctx path exits continuation second).run input = .ok ((), output) →
      Embedded stream output →
      (∀ source ∈ ControlContext.statement path tail second, source ∈ ControlContext.function ctx.fn) →
      TargetAt stream ctx.fn tail (labelAt (input.fresh+1)) →
      ∀ source ∈ ControlContext.statement path tail second, ∀ stmt,
        source.source = .statement stmt → DataStatement stmt → Resumption stream ctx.fn source)
    (run : (Certificate.statement ctx path exits continuation (.seq first second)).run input = .ok ((), output))
    (embedded : Embedded stream output)
    (includes : ∀ source ∈ ControlContext.statement path tail (.seq first second), source ∈ ControlContext.function ctx.fn)
    (target : TargetAt stream ctx.fn tail (labelAt (input.fresh+1))) :
    ∀ source ∈ ControlContext.statement path tail (.seq first second), ∀ stmt,
      source.source = .statement stmt → DataStatement stmt → Resumption stream ctx.fn source := by
  obtain ⟨core, coreRun, outputEq⟩ := statement_end run
  have coreEmbedded : Embedded stream core := embedded.before (tail_emit (.label (labelAt (input.fresh+1))))
    (by rw [outputEq]; rfl)
  change (do Certificate.statement ctx (path++[0]) exits (.statement second) first
             Certificate.statement ctx (path++[1]) exits continuation second).run
    (prefixState ctx path exits (.seq first second) input) = .ok ((), core) at coreRun
  rw [StateT.run_bind] at coreRun
  obtain ⟨pair, firstRun, secondRun⟩ := (bind_ok _ _ _).mp coreRun
  rcases pair with ⟨unitResult, middle⟩
  cases unitResult
  have middleEmbedded := coreEmbedded.before (tail_statement ctx (path++[1]) exits continuation second) secondRun
  have firstIncludes : ∀ source ∈ ControlContext.statement (path++[0]) (.statement second::tail) first,
      source ∈ ControlContext.function ctx.fn := by
    intro source member
    apply includes source
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, member, true_or, or_true]
  have secondIncludes : ∀ source ∈ ControlContext.statement (path++[1]) tail second,
      source ∈ ControlContext.function ctx.fn := by
    intro source member
    apply includes source
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, member, or_true]
  have firstTarget := TargetAt.same (Embedded.end_then_statement firstRun secondRun coreEmbedded)
    (root_target secondRun coreEmbedded (secondIncludes _ (source_root_mem _ _ _)))
  have secondTarget := TargetAt.same (Embedded.end_then_mark secondRun _ outputEq embedded) target
  intro source member stmt point data
  simp only [ControlContext.statement, List.mem_cons, List.mem_append] at member
  rcases member with root | left | right
  · subst source
    cases point
    cases data
  · exact firstIH firstRun middleEmbedded firstIncludes firstTarget source left stmt point data
  · exact secondIH secondRun coreEmbedded secondIncludes secondTarget source right stmt point data

#print axioms sequence_resumptions
end Validator.Lower.FragmentV1.Simulation.Statements.Data
