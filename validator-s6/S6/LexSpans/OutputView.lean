import S6.LexSpans.SourceHeader

/-!
[inferred] After the loop, consumed is either n or the next line on refusal
twenty. This output view carries that real value without strengthening entry.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual post-loop source observation.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine
set_option backward.isDefEq.respectTransparency false

structure ExitInfo (a : EntryInput) (c : Config) (state : LexState) (count consumed : Nat) : Prop where
  current : RootSplit.Current a c state count
  line : state.line ≤ a.n
  baseConsumed : state.base ≤ consumed
  bound : consumed ≤ a.n
  complete : state.nref<20 → state.base=a.n ∧ consumed=a.n
  stack : IndentStack a c a.scratch count consumed
  budget : RootBudget a {state with base:=consumed} count
  consumedRead : Inputs c [("consumed@5293",u64 consumed)]
  todo : c.todo = RootSplit.outerRest

theorem ExitInfo.exited (info : ExitInfo a c state count consumed) : RootSplit.Exited a c :=
  ⟨state,count,consumed,info.current,info.line,info.baseConsumed,info.bound,info.complete,info.stack,info.budget,info.consumedRead,info.todo⟩

structure OutputView (a : EntryInput) (c : Config) (scope : Scope) (state : LexState) (count consumed : Nat) : Prop where
  ir : RootSplit.Current a c state count
  params : Parameters a scope
  fields : Joint.FieldEntry.state scope state
  schema : Schema.StateOK scope
  irConsumed : Inputs c [("consumed@5293",u64 consumed)]
  countRead : machineRead scope.context scope.loans "count" = .ok (Val.nat .size count)
  consumedRead : machineRead scope.context scope.loans "consumed" = .ok (Val.nat .size consumed)
  writableState : (scope.readonly.contains "s" || scope.loans.contains "s") = false
  writableCount : (scope.readonly.contains "count" || scope.loans.contains "count") = false
  writableConsumed : (scope.readonly.contains "consumed" || scope.loans.contains "consumed") = false
  heap : Joint.Entry.heap c scope

theorem RootView.output (view : RootView a c scope state count) : OutputView a c scope state count a.n :=
  ⟨view.ir,view.params,view.fields,view.schema,view.irConsumed,view.countRead,view.consumed,
    view.writableState,view.writableCount,view.writableConsumed,view.heap⟩

theorem OutputView.root (view : OutputView a c scope state count a.n) : RootView a c scope state count :=
  ⟨view.ir,view.params,view.fields,view.schema,view.irConsumed,view.countRead,view.consumedRead,
    view.writableState,view.writableCount,view.writableConsumed,view.heap⟩

theorem OutputView.with_todo (view : OutputView a c scope state count consumed) :
    OutputView a {c with todo := todo} scope state count consumed :=
  ⟨⟨view.ir.1,Split.live_todo view.ir.2.1 _,view.ir.2.2⟩,view.params,view.fields,view.schema,view.irConsumed,
    view.countRead,view.consumedRead,view.writableState,view.writableCount,view.writableConsumed,view.heap⟩

end S6.LexSpans
