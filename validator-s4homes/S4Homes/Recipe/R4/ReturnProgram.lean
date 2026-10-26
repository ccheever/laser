import S4Homes.Recipe.R4.ReturnTrace
import S4Homes.Recipe.R4.Context
import S4Homes.R4.SyntaxReturnProgram

/-!
[observed] Ports the matching proved `S4Homes/R4/SyntaxReturnProgram.lean` row.
[inferred] Only configured builders and expression slices vary; primitive
syntax laws, the defined-only home relation and runtime recipes are reused.
-- @ref LLP 0002.003#118-s4-the-route — transport the proved homes row to atomic operands.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R4.Syntax
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

attribute [local irreducible] Growing NodeFree Tracks StateT.bind StateT.pure StateT.lift recipeExpression recipeStatement

def BuiltContext (p : Program) (candidate : AllocationCandidate) (ctx : S4Homes.Context) : Prop :=
  ctx.options = atomicWide ∧ ctx.program = p ∧ ctx.allocation = candidate ∧ ctx.fn ∈ p.functions ∧
    candidate.frames.find? (·.function == ctx.fn.name) = some ctx.frame ∧
    staticFrame p ctx.fn = .ok ctx.types ∧
    ctx.locations = ctx.frame.homes.foldl (fun map home => map.insert home.name home) {}

theorem function_returns (p : Program) (candidate : AllocationCandidate) (fn : Function)
    (hm : fn ∈ p.functions) (fresh : Nat) (output : BuildState)
    (h : recipeFunctionState atomicWide p candidate fn fresh = .ok output) :
    AllReturns (BuiltContext p candidate) output := by
  obtain ⟨frame,types,hf,ht⟩ := lowerFunction_lookups p candidate fn fresh output h
  let ctx : S4Homes.Context := ⟨atomicWide,p,candidate,fn,frame,types,
    frame.homes.foldl (fun map home => map.insert home.name home) {}⟩
  have good : BuiltContext p candidate ctx := ⟨rfl,rfl,rfl,hm,hf,ht,rfl⟩
  have mainTrack := tracks_statement (BuiltContext p candidate) ctx good []
    ⟨returnLabel fn.name,returnLabel fn.name,returnLabel fn.name⟩ rfl .endFunction fn.body
  have track : Tracks (BuiltContext p candidate) (recipeFunction atomicWide p candidate fn) := by
    simp only [recipeFunction,hf,requireSome,ht,fromIR,Except.mapError,lift_ok,pure_bind,
      atomicWide,literalWide,nozeroWide,Bool.not_true,Bool.false_eq_true,ite_false]
    simp only [Std.Legacy.Range.forIn_eq_forIn_range']
    repeat' first
      | exact mainTrack
      | exact tracks_nodeFree _ _ (growing_pure _) (nodeFree_pure _)
      | exact tracks_nodeFree _ _ (growing_ins _) (nodeFree_ins _)
      | exact tracks_nodeFree _ _ (growing_mark _) (nodeFree_mark _)
      | exact tracks_nodeFree _ _ (growing_ingress _) (nodeFree_ingress _)
      | exact tracks_nodeFree _ _ (growing_slot _ _ _ _) (nodeFree_slot _ _ _ _)
      | exact tracks_nodeFree _ _ (growing_constant _ _) (nodeFree_constant _ _)
      | exact tracks_nodeFree _ _ (growing_memoryAt _ _ _ _ _) (nodeFree_memoryAt _ _ _ _ _)
      | exact tracks_nodeFree _ _ (growing_throw _) (nodeFree_throw _)
      | exact tracks_nodeFree _ _ (growing_lift _) (nodeFree_lift _)
      | apply tracks_addNode; (intro es he; cases he)
      | apply tracks_forIn
      | apply tracks_bind
      | (intro)
      | split
  unfold Tracks at track
  apply track {fresh} () output (lowerFunctionState_run p candidate fn fresh output h)
  intro node hn
  simp at hn

attribute [local semireducible] Tracks

theorem returnRun_infix (ctx : S4Homes.Context) (node : SymbolicNode) (es : List Expr)
    (xs ys : List Item) (h : ReturnRun ctx node es xs) (hi : xs.IsInfix ys) :
    ReturnRun ctx node es ys := by
  obtain ⟨s,t,path,exits,cont,hn,hret,hr,hp⟩ := h
  exact ⟨s,t,path,exits,cont,hn,hret,hr,hp.trans hi⟩

-- Program lowering stores function accumulators in forward order.
theorem functions_returns (p : Program) (candidate : AllocationCandidate)
    (fns : List Function) (members : ∀ fn ∈ fns, fn ∈ p.functions)
    (fresh : Nat) (output : BuildState)
    (h : recipeFunctions atomicWide p candidate fns fresh = .ok output) :
    AllReturns (BuiltContext p candidate) {output with items := output.items.reverse} := by
  induction fns generalizing fresh output with
  | nil =>
    have he : ({fresh} : BuildState) = output := Except.ok.inj h
    subst output
    intro node hn
    simp at hn
  | cons fn rest ih =>
    rw [recipeFunctions] at h
    cases hh : recipeFunctionState atomicWide p candidate fn fresh with
    | error e => simp [hh,bind,Except.bind] at h
    | ok head =>
      cases ht : recipeFunctions atomicWide p candidate rest head.fresh with
      | error e => simp [hh,ht,bind,Except.bind] at h
      | ok tail =>
        have he : appendFunction head tail = output := by
          simpa [hh,ht,bind,Except.bind,pure,Except.pure] using h
        subst output
        have headReturns := function_returns p candidate fn (members fn (by simp)) fresh head hh
        have tailReturns := ih (fun fn hm => members fn (by simp [hm])) _ tail ht
        intro node hn es he
        simp only [appendFunction,List.mem_append,List.mem_reverse] at hn
        rcases hn with hn | hn
        · obtain ⟨ctx,hctx,hr⟩ := headReturns node hn es he
          refine ⟨ctx,hctx,returnRun_infix ctx node es _ _ hr ?_⟩
          exact ⟨[],tail.items,by simp [appendFunction]⟩
        · obtain ⟨ctx,hctx,hr⟩ := tailReturns node hn es he
          refine ⟨ctx,hctx,returnRun_infix ctx node es _ _ hr ?_⟩
          exact ⟨head.items.reverse,[],by simp [appendFunction]⟩

#print axioms function_returns
#print axioms functions_returns
end Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
