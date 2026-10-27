import SInline.BorrowedEntries
import S4Shape.V2.RootJoint.CallsNestedLiteral

-- @ref LLP 0002.003#118-s4-the-route — invoke a helper refinement on isolated borrowed entries and restore actual root callers across its complete nested execution.
namespace SInline.BorrowedEntries
open S4Shape S4Shape.V2.RootJoint.CallsNestedCallers
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
open S4Shape.Callee
open S4Shape.Callee.LiteWire (taskCalls)
variable {q : Program}
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem nested_runs {writes : EntryInput → Config → Addr → Prop} {mutable : List Name} (refines : S4Shape.Callee.FunctionRefines q fn vn P writes mutable)
    (i : Invocation q fn vn P)
    (sourceCallers : i.frozen.callers = []) (targetCallers : i.variant.callers = [])
    (emptyF : i.frozen.todo = []) (emptyV : i.variant.todo = [])
    (lookupF : lexerS3.function fn.name = .ok fn) (lookupV : q.function vn.name = .ok vn)
    (bodiesF : BodiesApart lexerS3 savedF) (bodiesV : BodiesApart q savedV) :
    ∃ values t u n k,
      Segment lexerS3 fn.body (appendCallers savedF i.frozen) .returned values t n ∧
      Segment q vn.body (appendCallers savedV i.variant) .returned values u k ∧
      AccessSafe lexerS3 i.af n {appendCallers savedF i.frozen with todo := .stmt fn.body :: i.frozen.todo} ∧
      AccessSafe q i.av k {appendCallers savedV i.variant with todo := .stmt vn.body :: i.variant.todo} ∧
      ImmutablePreserved lexerS3 i.af i.frozen.state.mem t.state.mem ∧
      ImmutablePreserved q i.av i.variant.state.mem u.state.mem ∧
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

#print axioms nested_runs
end SInline.BorrowedEntries
