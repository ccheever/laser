import S6.LexSpans.AttrExact
import S6.LexSpans.ReadEffects

/-!
[inferred] Successful-line attribute writes pair their exact source store and
IR body while retaining the full root view and all scalar observations.
-- @ref LLP 0002.003.001#8-the-s6-pilot — source/IR successful-line clear body.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Structural
open Hoare.CoreRules
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def attrRange : RootRangeCode where
  cursor := "$rangeCursor306"
  start := "$rangeStart304"
  finish := "$rangeEnd305"
  index := "j@8550"
  ann := attrAnn
  body := attrBody
  invariantSite := match attrAnn.invariants with | first::_ => first.site | [] => ⟨"",0,0,[]⟩
  invariants := rfl
  rank := rfl
  iteration := rfl
  checks := rfl
  extra := rfl
  indexDecl := rfl
  cursorDecl := rfl

structure AttrPair (a : EntryInput) (state : LexState) (count paid : Nat) (c : Config) (scope : Scope) (i : Nat) : Prop where
  view : RootView a c scope state count
  stack : IndentStack a c a.scratch count paid
  inputs : Inputs c (attrRange.inputs 0 i count)

theorem attr_pair_local (pair : AttrPair a state count paid c scope i) (path : Path a c t)
    (effect : Hoare.CoreRules.LocalEffect c.frame (RootSplit.Structural.keep ++ ["$rangeStart304","$rangeEnd305","$rangeCursor306"]) c.state t.state) :
    AttrPair a state count paid t scope i := by
  refine ⟨pair.view.read path.effect.1 path.effect.2.1 (RootPhysical.restrict_read_effect (ReadEffect.localUpdate effect)
      (by simp [RootPhysical.keep,RootSplit.Structural.keep,LexState.names])),
    RootPhysical.indent_same pair.stack effect.2.1 effect.2.2.1,?_⟩
  intro nv member
  rw [path.effect.1]
  exact (effect.2.2.2.2.2 nv.1 (by
    simp only [attrRange,RootRangeCode.inputs,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl|rfl <;> simp)).trans (pair.inputs nv member)

theorem attr_pair_body {rank : Nat} (pair : AttrPair a state count paid c scope i) (inside : i < count)
    (index : Inputs c [(attrRange.index,u64 i)])
    (todo : c.todo = .stmt attrRange.body::.loopNext attrRange.prep attrRange.cond attrRange.ann attrRange.body [rank]::rest) :
    ∃ t final, Path a c t ∧ t.todo = .loopNext attrRange.prep attrRange.cond attrRange.ann attrRange.body [rank]::rest ∧
      AttrPair a state count paid t final (i+1) ∧
      BodyPath fullLayouts fullProgram clearLevelSource (put scope "j" (Val.nat .size i)) .normal final ∧
      CopyRest scope final ∧ Keeps keep c t := by
  let base := {c with todo := .loopNext attrRange.prep attrRange.cond attrRange.ann attrRange.body [rank]::rest}
  have inputs : Inputs base (("j@8550",u64 i)::headerEnv i count) := by
    intro nv member
    rcases List.mem_cons.mp member with rfl|old
    · exact index _ (by simp [attrRange])
    · exact pair.inputs nv old
  obtain ⟨t,checked,live,effect,keeps,range,memory,initialized⟩ := attr_body_exact a base i count
    (Split.live_todo pair.view.ir.2.1 _) pair.view.ir.1 inside pair.stack.2.1 inputs
  have path : Path a c t := by
    have startEq : {base with todo := .stmt attrBody::base.todo} = c := Split.restore_todo todo
    simpa only [startEq] using path_of_checked checked (effect.weaken (fun _ wrote => attr_writes_root pair.view.ir.1 wrote))
  have current := current_after_attrs (pair.view.with_todo (todo := base.todo)).ir effect checked.immutable keeps
  have consumed : Inputs t [("consumed@5293",u64 a.n)] := by
    intro nv member; cases List.mem_singleton.mp member
    rw [keeps "consumed@5293" (by simp [keep])]
    exact pair.view.irConsumed ("consumed@5293",u64 a.n) (by simp)
  let entered := put scope "j" (Val.nat .size i)
  have localEffect : S6.ScanLine.LocalEffect ["j"] scope entered := S6.ScanLine.LocalEffect.put (by simp)
  have view := pair.view.local localEffect (by decide) (by decide) (by decide) (by
    intro name member; simp [parameterNames] at member
    rcases member with rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> simp)
  have readJ : machineRead entered.context entered.loans "j" = .ok (Val.nat .size i) :=
    read_put_scalar (pair.view.params.locals "j" (by decide))
  have geometry := level_source_geometry pair.view.ir.1 false
  have sourceBody : ScanLine.Prefix fullLayouts fullProgram clearLevelSource entered .normal (clearLevelScope a entered i) :=
    level_store_bool (field := "attributes") (fld := attributesField) (level_source_buffer view.params false)
      rfl (by have := pair.stack.2.1; omega) geometry.1 geometry.2 (by decide) (by decide)
      (ExprPath.var readJ) (ExprPath.boolean (b := false)) rfl
  have heap : Joint.Entry.heap t (clearLevelScope a entered i) := by
    constructor
    · simpa only [clearLevelScope,storeField,Hoare.storedState,recordAccess,State.markInitialized,attrField,
        levelAddress,attributesField,recordAddress,Nat.mul_comm,base,view.heap.1] using memory
    · simpa only [clearLevelScope,storeField,Hoare.storedState,recordAccess,State.markInitialized,attrField,
        levelAddress,attributesField,recordAddress,Nat.mul_comm,base,view.heap.2] using initialized
  have finalView : RootView a t (clearLevelScope a entered i) state count :=
    ⟨current,view.params.store,state_store view.fields,schema_store view.schema,consumed,
      view.countRead,view.consumed,view.writableState,view.writableCount,view.writableConsumed,heap⟩
  have pending : t.todo = base.todo := by cases checked.segment <;> assumption
  exact ⟨t,clearLevelScope a entered i,path,pending,⟨finalView,stack_after_attrs pair.view.ir.1 effect pair.stack,range⟩,
    sourceBody.to_path,(by
      intro name absent
      change machineRead entered.context entered.loans name = machineRead scope.context scope.loans name
      exact localEffect.machineRead (by simpa using absent)),keeps⟩

#print axioms attr_pair_body
end S6.LexSpans
