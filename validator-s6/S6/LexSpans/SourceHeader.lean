import S6.LexSpans.LineInit
import S6.LexSpans.Schema.State

/-!
[inferred] Source correspondence is carried with the S3 root resources at the
actual Scope. Inherited unrelated locals and both permission lists stay free.
-- @ref LLP 0002.003.001#8-the-s6-pilot — common root source invariant for stage composition.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

structure RootView (a : EntryInput) (c : Config) (source : Scope) (state : LexState) (count : Nat) : Prop where
  ir : RootSplit.Current a c state count
  params : Parameters a source
  fields : Joint.FieldEntry.state source state
  schema : Schema.StateOK source
  irConsumed : Inputs c [("consumed@5293",u64 a.n)]
  countRead : machineRead source.context source.loans "count" = .ok (Val.nat .size count)
  consumed : machineRead source.context source.loans "consumed" = .ok (Val.nat .size a.n)
  writableState : (source.readonly.contains "s" || source.loans.contains "s") = false
  writableCount : (source.readonly.contains "count" || source.loans.contains "count") = false
  writableConsumed : (source.readonly.contains "consumed" || source.loans.contains "consumed") = false
  heap : Joint.Entry.heap c source

theorem RootView.of_header (header : Header a head source) (schema : Schema.StateOK source) : RootView a head.c source head.s head.count :=
  ⟨RootPhysical.header_current header.ir,header.params,header.state,schema,(by intro pair member; cases List.mem_singleton.mp member; exact header.ir.2.2.2.2.1 _ (by simp)),header.count,header.consumed,
    header.writableState,header.writableCount,header.writableConsumed,header.shared.1,header.shared.2.1⟩

theorem RootView.with_todo (view : RootView a c s state count) : RootView a {c with todo := todo} s state count :=
  ⟨⟨view.ir.1,Split.live_todo view.ir.2.1 _,view.ir.2.2⟩,view.params,view.fields,view.schema,view.irConsumed,view.countRead,view.consumed,
    view.writableState,view.writableCount,view.writableConsumed,view.heap⟩

theorem RootView.local (view : RootView a c s state count)
    (effect : S6.ScanLine.LocalEffect writes s t) (unchanged : "s" ∉ writes) (countSame : "count" ∉ writes)
    (consumedSame : "consumed" ∉ writes) (paramsSame : ∀ name ∈ parameterNames, name ∉ writes) :
    RootView a c t state count := by
  obtain ⟨actual,read,agree⟩ := view.fields
  have state : Joint.FieldEntry.state t state :=
    ⟨actual,(effect.machineRead unchanged).trans read,agree⟩
  refine ⟨view.ir,view.params.local effect paramsSame,state,?_,view.irConsumed,
    (effect.machineRead countSame).trans view.countRead,(effect.machineRead consumedSame).trans view.consumed,?_,?_,?_,?_,?_⟩
  · obtain ⟨fields,read,plain⟩ := view.schema
    exact ⟨fields,(effect.machineRead unchanged).trans read,plain⟩
  · simpa only [effect.loans,effect.readonly "s" unchanged] using view.writableState
  · simpa only [effect.loans,effect.readonly "count" countSame] using view.writableCount
  · simpa only [effect.loans,effect.readonly "consumed" consumedSame] using view.writableConsumed
  · exact view.heap.1.trans (congrArg State.mem effect.heap).symm
  · exact view.heap.2.trans (congrArg State.initialized effect.heap).symm

theorem RootView.read (view : RootView a c source state count)
    (frame : t.frame = c.frame) (callers : t.callers = c.callers)
    (effect : Hoare.CoreRules.ReadEffect RootPhysical.keep c.frame c.state t.state) :
    RootView a t source state count :=
  ⟨RootPhysical.current_read view.ir frame callers effect,view.params,view.fields,view.schema,
    RootPhysical.inputs_read view.irConsumed frame effect (by simp [RootPhysical.keep]),
    view.countRead,view.consumed,view.writableState,view.writableCount,view.writableConsumed,
    effect.1.2.1.trans view.heap.1,effect.1.2.2.1.trans view.heap.2⟩

theorem RootView.at_ir (view : RootView a c source state count)
    (current : RootSplit.Current a t state count) (consumed : Inputs t [("consumed@5293",u64 a.n)])
    (heap : Joint.Entry.heap t source) : RootView a t source state count :=
  ⟨current,view.params,view.fields,view.schema,consumed,view.countRead,view.consumed,
    view.writableState,view.writableCount,view.writableConsumed,heap⟩

end S6.LexSpans
