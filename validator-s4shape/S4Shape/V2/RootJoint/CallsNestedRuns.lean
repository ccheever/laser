import S4Shape.V2.RootJoint.CallsNestedSyntax
import S4Shape.V2.RootJoint.CallsRootResources

-- @ref LLP 0002.003#118-s4-the-route — invoke a helper refinement on isolated borrowed entries and restore actual root callers across its complete nested execution.
namespace S4Shape.V2.RootJoint.CallsNestedCallers
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
open S4Shape.Callee
open S4Shape.Callee.LiteWire (taskCalls)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem segment_append (run : Segment p statement c .returned values t n)
    (apart : DisjointThrough p saved n {c with todo := .stmt statement :: c.todo}) :
    Segment p statement (appendCallers saved c) .returned values (appendCallers saved t) n := by
  cases run with
  | returned path pending scope evaluated =>
    exact .returned (steps_append path apart) pending (congrArg (· ++ saved) scope) evaluated

theorem effect_append (effect : Effect fn c t allowed mutable) :
    Effect fn (appendCallers saved c) (appendCallers saved t) allowed mutable := by
  rcases effect with ⟨frame,callers,grows,fresh,bytes,init,cells,params,trace⟩
  exact ⟨frame,congrArg (· ++ saved) callers,grows,fresh,bytes,init,cells,params,trace⟩

theorem initial_apart {c : Config} (bodies : BodiesApart p saved) (lookup : p.function fn.name = .ok fn)
    (empty : c.todo = []) (callers : c.callers = []) : Apart saved {c with todo := .stmt fn.body :: c.todo} := by
  refine ⟨?_,?_⟩
  · rw [empty]; exact bodies fn.name fn lookup
  · simp [callers]

theorem nested_runs {writes : EntryInput → Config → Addr → Prop} {mutable : List Name} (refines : S4Shape.Callee.FunctionRefines shapeProgram fn vn P writes mutable)
    (i : Invocation shapeProgram fn vn P)
    (sourceCallers : i.frozen.callers = []) (targetCallers : i.variant.callers = [])
    (emptyF : i.frozen.todo = []) (emptyV : i.variant.todo = [])
    (lookupF : lexerS3.function fn.name = .ok fn) (lookupV : shapeProgram.function vn.name = .ok vn)
    (bodiesF : BodiesApart lexerS3 savedF) (bodiesV : BodiesApart shapeProgram savedV) :
    ∃ values t u n k,
      Segment lexerS3 fn.body (appendCallers savedF i.frozen) .returned values t n ∧
      Segment shapeProgram vn.body (appendCallers savedV i.variant) .returned values u k ∧
      AccessSafe lexerS3 i.af n {appendCallers savedF i.frozen with todo := .stmt fn.body :: i.frozen.todo} ∧
      AccessSafe shapeProgram i.av k {appendCallers savedV i.variant with todo := .stmt vn.body :: i.variant.todo} ∧
      ImmutablePreserved lexerS3 i.af i.frozen.state.mem t.state.mem ∧
      ImmutablePreserved shapeProgram i.av i.variant.state.mem u.state.mem ∧
      Effect fn (appendCallers savedF i.frozen) t (writes i.af i.frozen) mutable ∧
      Effect vn (appendCallers savedV i.variant) u (writes i.af i.frozen) mutable ∧ PublicEqual (Public i.af) t u ∧
      (∀ cell, i.entries.cells.owns cell → t.state.cells cell = u.state.cells (i.entries.cells.rename cell)) := by
  obtain ⟨values,t,u,n,k,runF,runV,safeF,safeV,immutableF,immutableV,exit_⟩ :=
    refines i.af i.av i.frozen i.variant i.pre i.entries i.same i.contract i.pools
  have plainF := disjoint_through bodiesF (initial_apart bodiesF lookupF emptyF sourceCallers) (n := n)
  have plainV := disjoint_through bodiesV (initial_apart bodiesV lookupV emptyV targetCallers) (n := k)
  exact ⟨values,appendCallers savedF t,appendCallers savedV u,n,k,
    segment_append runF plainF,segment_append runV plainV,safe_append runF.path plainF safeF,
    safe_append runV.path plainV safeV,immutableF,immutableV,effect_append exit_.2.2.2.1,effect_append exit_.2.2.2.2,exit_.1,exit_.2.2.1⟩

def NoRootCalls (p : Program) : Prop := p.functions.all (fun fn =>
  (Showcase.FragmentV1.calls fn.body).all (fun name => name != "lex_spans")) = true

theorem bodies_of_no_root_calls (bodies : NoRootCalls p)
    (roots : ∀ caller ∈ saved, caller.frame.function = "lex_spans") : BodiesApart p saved := by
  intro name fn lookup task member callee used
  have eq := List.mem_singleton.mp member
  subst task
  have excluded := List.all_eq_true.mp (List.all_eq_true.mp bodies fn (Frames.function_lookup p name fn lookup).1)
    callee used
  have different : callee ≠ "lex_spans" := by simpa using excluded
  apply List.any_eq_false.mpr
  intro caller member
  simp only [roots caller member]
  simpa only [beq_iff_eq] using Ne.symm different

#print axioms nested_runs
#print axioms bodies_of_no_root_calls
end S4Shape.V2.RootJoint.CallsNestedCallers
