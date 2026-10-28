import S6.LexSpans.RestoreExact
import S6.LexSpans.RangeJoint
import Validator.Showcase.LexerCore.RootIndentScan.FocusRead
import Validator.Showcase.LexerCore.RootRecovery.Recovered

/-!
[inferred] The restoration range owns its saved stack and growing initialized
live prefix. Its source State and heap correspond at each actual j binding.
-- @ref LLP 0002.003.001#8-the-s6-pilot — paired recovery range invariant/body.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Recovery
open Hoare
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def restoreRangeCode : RootRangeCode where
  cursor := "$rangeCursor274"
  start := "$rangeStart272"
  finish := "$rangeEnd273"
  index := "j@8094"
  ann := copyAnn
  body := copyBody
  invariantSite := ⟨"lexer.lsr",291,7,[]⟩
  invariants := rfl
  rank := rfl
  iteration := rfl
  checks := rfl
  extra := rfl
  indexDecl := rfl
  cursorDecl := rfl

def restoreProtected : List Name := RootSplit.Structural.keep ++ ["$rangeCursor274","$rangeStart272","$rangeEnd273"]

theorem recovery_current (ready : Ready a c state count depth next code bad) : Current a c state count :=
  ⟨ready.buffers,ready.live,ready.callers,ready.bounded,current_reads ready.reads,ready.tokens,ready.refs⟩

theorem recovery_consumed (ready : Ready a c state count depth next code bad) : Inputs c [("consumed@5293",u64 a.n)] := by
  intro nv member; cases List.mem_singleton.mp member
  exact ready.reads ("consumed@5293",u64 a.n) (by simp [commonEnv])

structure RestorePair (a : EntryInput) (l : Line) (state : LexState) (depth code bad : Nat)
    (c : Config) (scope : Scope) (i : Nat) : Prop where
  inv : CopyInv a c state l.header.count depth l.next code bad i
  source : LineSource a c scope l state l.header.count depth code bad
  inputs : Inputs c (loopEnv a state l.header.count depth l.next code bad i)

theorem restore_pair_local (pair : RestorePair a l state depth code bad c scope i) (path : Path a c t)
    (effect : Hoare.CoreRules.LocalEffect c.frame restoreProtected c.state t.state) :
    RestorePair a l state depth code bad t scope i := by
  have common : Inputs t (commonEnv a state l.header.count l.header.count depth l.next code bad) := by
    apply RootSplit.IndentScan.local_inputs effect path.effect.1 pair.inv.ready.reads
    simp [commonEnv,restoreProtected,RootSplit.Structural.keep,LexState.values]
  have inputs : Inputs t (loopEnv a state l.header.count depth l.next code bad i) := by
    apply RootSplit.IndentScan.local_inputs effect path.effect.1 pair.inputs
    simp [loopEnv,commonEnv,restoreProtected,RootSplit.Structural.keep,LexState.values]
  exact ⟨pair.inv.local path.effect.1 path.effect.2.1 effect common,
    pair.source.read path.effect.1 path.effect.2.1 (RootPhysical.restrict_read_effect (Hoare.CoreRules.ReadEffect.localUpdate effect)
      (by simp [RootPhysical.keep,restoreProtected,RootSplit.Structural.keep,LexState.names])),inputs⟩

theorem restore_pair_body {rank : Nat} (pair : RestorePair a l state depth code bad c scope i)
    (inside : i < l.header.count) (index : Inputs c [(restoreRangeCode.index,u64 i)])
    (todo : c.todo = .stmt restoreRangeCode.body::.loopNext restoreRangeCode.prep restoreRangeCode.cond restoreRangeCode.ann restoreRangeCode.body [rank]::rest) :
    ∃ t final, Path a c t ∧ t.todo = .loopNext restoreRangeCode.prep restoreRangeCode.cond restoreRangeCode.ann restoreRangeCode.body [rank]::rest ∧
      RestorePair a l state depth code bad t final (i+1) ∧
      BodyPath fullLayouts fullProgram restoreBodySource (put scope "j" (Val.nat .size i)) .normal final ∧ CopyRest scope final := by
  let base := {c with todo := .loopNext restoreRangeCode.prep restoreRangeCode.cond restoreRangeCode.ann restoreRangeCode.body [rank]::rest}
  have inputs : Inputs base (("j@8094",u64 i)::loopEnv a state l.header.count depth l.next code bad i) := by
    intro nv member
    rcases List.mem_cons.mp member with rfl|old
    · exact index _ (by simp [restoreRangeCode])
    · exact pair.inputs nv old
  obtain ⟨t,checked,afterInv,effect,afterInputs,memory,initialized⟩ := restore_body_exact (pair.inv.todo base.todo) inputs inside
  have path : Path a c t := by
    have startEq : {base with todo := .stmt copyBody::base.todo} = c := Split.restore_todo todo
    have startEq' : {c with todo := .stmt copyBody::base.todo} = c := Split.restore_todo todo
    simpa only [startEq'] using checked_path checked effect
  let entered := put scope "j" (Val.nat .size i)
  have enteredSource := pair.source.aux (final := entered) (S6.ScanLine.LocalEffect.put (by simp))
  have readJ : machineRead entered.context entered.loans "j" = .ok (Val.nat .size i) :=
    read_put_scalar (pair.source.view.params.locals "j" (by decide))
  have sourceBody := restore_source enteredSource.view.params pair.inv.ready.buffers enteredSource.view.heap
    pair.inv.ready.saved.2.2.2.1 inside pair.inv.ready.saved.2.1 readJ
  have shared := restore_shared (a := a) (i := i) enteredSource.view.heap
  have heap : Joint.Entry.heap t (restoreScopeCopy a entered i) := ⟨memory.trans shared.1,initialized.trans shared.2⟩
  have view : RootView a t (restoreScopeCopy a entered i) state l.header.count :=
    ⟨recovery_current afterInv.ready,enteredSource.view.params.store.store,
      state_store (state_store enteredSource.view.fields),schema_store (schema_store enteredSource.view.schema),
      recovery_consumed afterInv.ready,enteredSource.view.countRead,enteredSource.view.consumed,
      enteredSource.view.writableState,enteredSource.view.writableCount,enteredSource.view.writableConsumed,heap⟩
  have sourceAfter : LineSource a t (restoreScopeCopy a entered i) l state l.header.count depth code bad :=
    ⟨view,enteredSource.line.after (fun _ _ => rfl),enteredSource.savedCount,enteredSource.savedDepthRead,
      enteredSource.refusal,enteredSource.badCol,enteredSource.writableRefusal,enteredSource.writableBad⟩
  have pending : t.todo = base.todo := by cases checked.segment <;> assumption
  exact ⟨t,restoreScopeCopy a entered i,path,pending,⟨afterInv,sourceAfter,afterInputs⟩,sourceBody.to_path,
    fun name absent => read_put_other (s := scope) (name := "j") (value := Val.nat .size i) absent⟩

#print axioms restore_pair_body
end S6.LexSpans
