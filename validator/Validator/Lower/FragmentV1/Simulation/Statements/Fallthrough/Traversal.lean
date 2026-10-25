import Validator.Lower.FragmentV1.Simulation.Statements.Fallthrough.Paths
import Validator.Lower.FragmentV1.Simulation.Statements.Fallthrough.Shape

/-!
[inferred] Continuation-passing traversal of the successful statement builder.
The external continuation is at the emitted end position; each recursive
call constructs the continuation appropriate to its complete source tail.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — close erased steps through enclosing joins without dropping pending tasks.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements.Fallthrough
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

theorem split_run {first second : Build Unit} {input output : BuildState}
    (run : (do first; second).run input = .ok ((), output)) :
    ∃ middle, first.run input = .ok ((), middle) ∧ second.run middle = .ok ((), output) := by
  rw [StateT.run_bind] at run
  obtain ⟨pair, firstRun, secondRun⟩ := (bind_ok _ _ _).mp run
  rcases pair with ⟨value, middle⟩
  cases value
  exact ⟨middle, firstRun, secondRun⟩

theorem erased_position {ctx : Context} {path : List Nat} {exits : Exits}
    {continuation : ControlPoint} {stmt : Stmt} {input output : BuildState} {before : List Item}
    (erased : AtomicErased stmt)
    (run : (statement ctx path exits continuation stmt).run input = .ok ((), output)) :
    position before output = position before input := by
  have body := statement_body_run run
  cases erased <;> cases body <;>
    simp [position, prefixState, itemBytes_append, itemBytes]

def ErasedAt (source : ControlContext.Node) : Prop :=
  ∃ stmt, source.source = .statement stmt ∧ AtomicErased stmt

def Traverses (image : Image) (fn : Function) (nodes : List ControlContext.Node) : Prop :=
  ∀ source ∈ nodes, ErasedAt source →
    ∃ offset, Target image fn source offset ∧ Resume image fn source.tail offset

def StatementTraversal {image : Image} (stream : Stream image) (before : List Item)
    (ctx : Context) (stmt : Stmt) : Prop :=
  ∀ {path exits continuation input output tail},
    (statement ctx path exits continuation stmt).run input = .ok ((), output) →
    Embedded stream before output →
    (∀ node ∈ ControlContext.statement path tail stmt, node ∈ ControlContext.function ctx.fn) →
    Resume image ctx.fn tail (position before output) →
    Traverses image ctx.fn (ControlContext.statement path tail stmt)

theorem traverses_atomic {image : Image} {stream : Stream image} {before : List Item}
    {ctx : Context} {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {stmt : Stmt} {input output : BuildState} {tail : List ControlPoint}
    (erased : AtomicErased stmt)
    (run : (statement ctx path exits continuation stmt).run input = .ok ((), output))
    (embedded : Embedded stream before output)
    (resume : Resume image ctx.fn tail (position before output)) :
    ∃ offset, Target image ctx.fn ⟨path, .statement stmt, tail⟩ offset ∧
      Resume image ctx.fn tail offset := by
  refine ⟨position before input, statement_target run embedded, ?_⟩
  simpa only [erased_position erased run] using resume

theorem traverses_seq {image : Image} {stream : Stream image} {before : List Item}
    {ctx : Context} {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {first second : Stmt} {input output : BuildState} {tail : List ControlPoint}
    (firstIH : ∀ {path exits continuation input output tail},
      (statement ctx path exits continuation first).run input = .ok ((), output) →
      Embedded stream before output →
      (∀ node ∈ ControlContext.statement path tail first, node ∈ ControlContext.function ctx.fn) →
      Resume image ctx.fn tail (position before output) →
      Traverses image ctx.fn (ControlContext.statement path tail first))
    (secondIH : ∀ {path exits continuation input output tail},
      (statement ctx path exits continuation second).run input = .ok ((), output) →
      Embedded stream before output →
      (∀ node ∈ ControlContext.statement path tail second, node ∈ ControlContext.function ctx.fn) →
      Resume image ctx.fn tail (position before output) →
      Traverses image ctx.fn (ControlContext.statement path tail second))
    (run : (statement ctx path exits continuation (.seq first second)).run input = .ok ((), output))
    (embedded : Embedded stream before output)
    (includes : ∀ node ∈ ControlContext.statement path tail (.seq first second),
      node ∈ ControlContext.function ctx.fn)
    (resume : Resume image ctx.fn tail (position before output)) :
    Traverses image ctx.fn (ControlContext.statement path tail (.seq first second)) := by
  have body := statement_body_run run
  simp only [statementCore, bind_assoc] at body
  change (do statement ctx (path++[0]) exits (.statement second) first
             statement ctx (path++[1]) exits continuation second
             mark (labelAt (input.fresh+1))).run (prefixState ctx path exits (.seq first second) input) =
    .ok ((), output) at body
  obtain ⟨middle, firstRun, restRun⟩ := split_run body
  obtain ⟨last, secondRun, finishRun⟩ := split_run restRun
  have lastEmbedded := embedded_before (tail_emit _) finishRun embedded
  have middleEmbedded := embedded_before (tail_statement _ _ _ _ _) secondRun lastEmbedded
  have firstIncluded : ∀ node ∈ ControlContext.statement (path++[0]) (.statement second::tail) first,
      node ∈ ControlContext.function ctx.fn := by
    intro node member
    apply includes node
    rw [ControlContext.statement]
    exact List.mem_cons_of_mem _ (List.mem_append_left _ member)
  have secondIncluded : ∀ node ∈ ControlContext.statement (path++[1]) tail second,
      node ∈ ControlContext.function ctx.fn := by
    intro node member
    apply includes node
    rw [ControlContext.statement]
    exact List.mem_cons_of_mem _ (List.mem_append_right _ member)
  have secondMember := secondIncluded _ (source_root_mem _ _ _)
  have secondTarget := statement_target (tail := tail) secondRun lastEmbedded
  have firstResume : Resume image ctx.fn (.statement second::tail) (position before middle) :=
    resume_target secondMember secondTarget
  have secondResume : Resume image ctx.fn tail (position before last) := by
    simpa only [position_mark finishRun] using resume
  have firstDone := firstIH firstRun middleEmbedded firstIncluded firstResume
  have secondDone := secondIH secondRun lastEmbedded secondIncluded secondResume
  intro source member erased
  rw [ControlContext.statement] at member
  rcases List.mem_cons.mp member with root | inner
  · subst source
    obtain ⟨stmt, point, erased⟩ := erased
    cases point
    cases erased
  · rcases List.mem_append.mp inner with left | right
    · exact firstDone source left erased
    · exact secondDone source right erased

#print axioms traverses_seq
end Validator.Lower.FragmentV1.Simulation.Statements.Fallthrough
