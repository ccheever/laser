import S6.LexSpans.RootRest
import S6.LexSpans.CopyRange

/-!
[inferred] One actual source copy body is paired with S3's checked two-store
body. The source range binds j before entering, while IR performs its own prep.
-- @ref LLP 0002.003.001#8-the-s6-pilot — joint snapshot copy iteration at the actual Scope.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {rank : Nat} {rest : List Task}

theorem copy_pair_body (pair : CopyPair a current count c source i) (inside : i < count)
    (cap : count ≤ 5793) (index : Inputs c [(copyRange.index,u64 i)])
    (todo : c.todo = .stmt copyRange.body::.loopNext copyRange.prep copyRange.cond copyRange.ann copyRange.body [rank]::rest) :
    ∃ t final, RootSplit.Path a c t ∧
      t.todo = .loopNext copyRange.prep copyRange.cond copyRange.ann copyRange.body [rank]::rest ∧
      CopyPair a current count t final (i+1) ∧
      BodyPath fullLayouts fullProgram copyBodySource (put source "j" (Val.nat .size i)) .normal final ∧ CopyRest source final ∧ RootSplit.Structural.Keeps RootSplit.Structural.keep c t := by
  let base := {c with todo := .loopNext copyRange.prep copyRange.cond copyRange.ann copyRange.body [rank]::rest}
  have inputs : Inputs base (("j@6629",u64 i)::RootSplit.Snapshot.copyHeaderEnv i count) := by
    intro nv member
    rcases List.mem_cons.mp member with rfl | old
    · exact index _ (by simp [copyRange])
    · exact pair.inputs nv old
  obtain ⟨t,checked,live,effect,keeps,stack,copied,afterInputs,mem,init⟩ :=
    copy_body_exact a base i count current.base (Split.live_todo pair.view.ir.2.1 _) pair.view.ir.1 pair.stack pair.copied inside cap inputs
  have path : RootSplit.Path a c t := by
    have p := RootSplit.Structural.path_of_checked checked (effect.weaken (fun _ wrote => RootSplit.Snapshot.saved_writes_root wrote))
    have startEq : {base with todo := .stmt RootSplit.Snapshot.copyBody::base.todo} = c := by
      change {c with todo := .stmt copyRange.body::.loopNext copyRange.prep copyRange.cond copyRange.ann copyRange.body [rank]::rest} = c
      exact Split.restore_todo todo
    simpa only [startEq] using p
  have currentIR := RootSplit.Snapshot.current_after_saved (pair.view.with_todo (todo := base.todo)).ir effect checked.immutable keeps
  have consumed : Inputs t [("consumed@5293",u64 a.n)] := by
    intro nv member
    cases List.mem_singleton.mp member
    rw [keeps "consumed@5293" (by simp [RootSplit.Structural.keep])]
    exact pair.view.irConsumed ("consumed@5293",u64 a.n) (by simp)
  let entered := put source "j" (Val.nat .size i)
  have enterEffect : S6.ScanLine.LocalEffect ["j"] source entered := S6.ScanLine.LocalEffect.put (by simp)
  have enteredView := pair.view.local enterEffect (by decide) (by decide) (by decide) (by
    intro name member
    simp [parameterNames] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp)
  have readJ : machineRead entered.context entered.loans "j" = .ok (Val.nat .size i) :=
    read_put_scalar (pair.view.params.locals "j" (by decide))
  let final := copyScope a entered i
  have sourceBody : BodyPath fullLayouts fullProgram copyBodySource entered .normal final :=
    (copy_source enteredView.params pair.view.ir.1 enteredView.heap pair.stack.2.2.2.1 inside cap readJ).to_path
  have heapModel := copy_shared (a := a) (i := i) enteredView.heap
  have heap : Joint.Entry.heap t final := ⟨mem.trans heapModel.1,init.trans heapModel.2⟩
  have finalView : RootView a t final current count :=
    ⟨currentIR,enteredView.params.store.store,enteredView.fields,enteredView.schema,consumed,
      enteredView.countRead,enteredView.consumed,enteredView.writableState,enteredView.writableCount,enteredView.writableConsumed,heap⟩
  have pending : t.todo = base.todo := by cases checked.segment <;> assumption
  have roots : CopyRest source final := by
    intro name absent
    exact read_put_other (s := source) (name := "j") (value := Val.nat .size i)
      absent
  exact ⟨t,final,path,pending,⟨finalView,stack,copied,afterInputs⟩,sourceBody,roots,keeps⟩

#print axioms copy_pair_body
end S6.LexSpans
