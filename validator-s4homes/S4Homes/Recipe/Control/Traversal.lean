import S4Homes.Recipe.Control.Paths
import S4Homes.R3.Control.Traversal
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.Functions

/-!
[observed] Syntax transport of the matching proved nozeroWide R3 module.
Option-independent primitives and execution lemmas are imported unchanged.
-- @ref LLP 0002.003#118-s4-the-route — transport proved control rows to atomic operand recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Control
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R3
open R3.Control
open Simulation.Statements
set_option Elab.async false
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

theorem erased_position {ctx : S4Homes.Context} {path : List Nat} {exits : Exits}
    {continuation : ControlPoint} {stmt : Stmt} {input output : BuildState} {before : List Item}
    (erased : R3.AtomicErased stmt)
    (run : (S4Homes.recipeStatement ctx path exits continuation stmt).run input = .ok ((), output)) :
    R3.Control.position before output = R3.Control.position before input := by
  have body := statement_body_run run
  cases erased <;> cases body <;>
    simp [R3.Control.position, prefixState, R3.Control.itemBytes_append, itemBytes]

def ErasedAt (source : ControlContext.Node) : Prop :=
  ∃ stmt, source.source = .statement stmt ∧ R3.AtomicErased stmt

def Traverses (image : Image) (fn : Function) (nodes : List ControlContext.Node) : Prop :=
  ∀ source ∈ nodes, ErasedAt source →
    ∃ offset, R3.Control.Target image fn source offset ∧ R3.Control.Resume image fn source.tail offset

def StatementTraversal {image : Image} (stream : R3.Control.Stream image) (before : List Item)
    (ctx : S4Homes.Context) (stmt : Stmt) : Prop :=
  ∀ {path exits continuation input output tail},
    (S4Homes.recipeStatement ctx path exits continuation stmt).run input = .ok ((), output) →
    R3.Control.Embedded stream before output →
    (∀ node ∈ ControlContext.statement path tail stmt, node ∈ ControlContext.function ctx.fn) →
    R3.Control.Resume image ctx.fn tail (R3.Control.position before output) →
    Traverses image ctx.fn (ControlContext.statement path tail stmt)

theorem traverses_atomic {image : Image} {stream : R3.Control.Stream image} {before : List Item}
    {ctx : S4Homes.Context} {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {stmt : Stmt} {input output : BuildState} {tail : List ControlPoint}
    (erased : R3.AtomicErased stmt)
    (run : (S4Homes.recipeStatement ctx path exits continuation stmt).run input = .ok ((), output))
    (embedded : R3.Control.Embedded stream before output)
    (resume : R3.Control.Resume image ctx.fn tail (R3.Control.position before output)) :
    ∃ offset, R3.Control.Target image ctx.fn ⟨path, .statement stmt, tail⟩ offset ∧
      R3.Control.Resume image ctx.fn tail offset := by
  refine ⟨R3.Control.position before input, statement_target run embedded, ?_⟩
  simpa only [erased_position erased run] using resume

theorem traverses_seq {image : Image} {stream : R3.Control.Stream image} {before : List Item}
    {ctx : S4Homes.Context} {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {first second : Stmt} {input output : BuildState} {tail : List ControlPoint}
    (firstIH : ∀ {path exits continuation input output tail},
      (S4Homes.recipeStatement ctx path exits continuation first).run input = .ok ((), output) →
      R3.Control.Embedded stream before output →
      (∀ node ∈ ControlContext.statement path tail first, node ∈ ControlContext.function ctx.fn) →
      R3.Control.Resume image ctx.fn tail (R3.Control.position before output) →
      Traverses image ctx.fn (ControlContext.statement path tail first))
    (secondIH : ∀ {path exits continuation input output tail},
      (S4Homes.recipeStatement ctx path exits continuation second).run input = .ok ((), output) →
      R3.Control.Embedded stream before output →
      (∀ node ∈ ControlContext.statement path tail second, node ∈ ControlContext.function ctx.fn) →
      R3.Control.Resume image ctx.fn tail (R3.Control.position before output) →
      Traverses image ctx.fn (ControlContext.statement path tail second))
    (run : (S4Homes.recipeStatement ctx path exits continuation (.seq first second)).run input = .ok ((), output))
    (embedded : R3.Control.Embedded stream before output)
    (includes : ∀ node ∈ ControlContext.statement path tail (.seq first second),
      node ∈ ControlContext.function ctx.fn)
    (resume : R3.Control.Resume image ctx.fn tail (R3.Control.position before output)) :
    Traverses image ctx.fn (ControlContext.statement path tail (.seq first second)) := by
  have body := statement_body_run run
  simp only [statementCore, bind_assoc] at body
  change (do S4Homes.recipeStatement ctx (path++[0]) exits (.statement second) first
             S4Homes.recipeStatement ctx (path++[1]) exits continuation second
             mark (labelAt (input.fresh+1))).run (prefixState ctx path exits (.seq first second) input) =
    .ok ((), output) at body
  obtain ⟨middle, firstRun, restRun⟩ := split_run body
  obtain ⟨last, secondRun, finishRun⟩ := split_run restRun
  have lastEmbedded := R3.Control.embedded_before (R3.Control.tail_emit _) finishRun embedded
  have middleEmbedded := R3.Control.embedded_before (tail_statement _ _ _ _ _) secondRun lastEmbedded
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
  have firstResume : R3.Control.Resume image ctx.fn (.statement second::tail) (R3.Control.position before middle) :=
    R3.Control.resume_target secondMember secondTarget
  have secondResume : R3.Control.Resume image ctx.fn tail (R3.Control.position before last) := by
    simpa only [R3.Control.position_mark finishRun] using resume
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
end Validator.Lower.FragmentV1.S4Homes.Recipe.Control
