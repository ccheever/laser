import S6.LexSpans.ClearExact
import S6.LexSpans.LineStore
import S6.LexSpans.LevelShared

/-!
[inferred] The actual single attribute write has precisely S3's complete memory
model. Padding and every untouched initialized bit are preserved extensionally.
-- @ref LLP 0002.003.001#8-the-s6-pilot — paired attribute-clear iteration.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def clearRangeCodeJoint : RootRangeCode where
  cursor := "$rangeCursor250"
  start := "$rangeStart248"
  finish := "$rangeEnd249"
  index := "j@7724"
  ann := loopAnn clearLoop
  body := loopBody clearLoop
  invariantSite := ⟨"lexer.lsr",274,11,[]⟩
  invariants := rfl
  rank := rfl
  iteration := rfl
  checks := rfl
  extra := rfl
  indexDecl := rfl
  cursorDecl := rfl

def clearLevelSource : List Surface.Stmt := [.set (.element "levels" (.var "j") "attributes") (.boolean false)]
def clearLevelScope (a : EntryInput) (scope : Scope) (i : Nat) : Scope :=
  storeField scope (recordAddress a.scratch i 8) attributesField (.bool false)

theorem clear_level_shared (heap : Joint.Entry.heap c scope) :
    Joint.Entry.heap {c with state := clearModel a c.state i} (clearLevelScope a scope i) := by
  constructor
  · simp only [clearLevelScope,storeField,clearModel,Hoare.storedState,recordAccess,State.markInitialized,
      levelByte,LevelField.field,attributesField,recordAddress,Nat.mul_comm,heap.1]
  · simp only [clearLevelScope,storeField,clearModel,Hoare.storedState,recordAccess,State.markInitialized,
      levelByte,LevelField.field,attributesField,recordAddress,Nat.mul_comm,heap.2]

theorem clear_body_source_joint (ctx : LineContext a c l state count depth)
    (source : LineSource a c scope l state count depth code bad)
    (stack : IndentStack a c a.scratch count l.pos) (held : Inputs c (indentHeld indent))
    (range : Inputs c (clearRangeCodeJoint.inputs 0 i count)) (index : Inputs c [(clearRangeCodeJoint.index,u64 i)])
    (inside : i < count) (todo : c.todo = .stmt clearRangeCodeJoint.body::rest) :
    ∃ t final, Path a c t ∧ t.todo = rest ∧ LineContext a t l state count depth ∧
      LineSource a t final l state count depth code bad ∧ IndentStack a t a.scratch count l.pos ∧
      Inputs t (indentHeld indent) ∧ Inputs t (clearRangeCodeJoint.inputs 0 (i+1) count) ∧
      BodyPath fullLayouts fullProgram clearLevelSource (put scope "j" (Val.nat .size i)) .normal final := by
  obtain ⟨t,path,todo,ctxAfter,stackAfter,heldAfter,rangeAfter,memory,initialized⟩ := clear_body_exact a c l state count depth indent i rest
    ctx stack held range index inside todo
  let entered := put scope "j" (Val.nat .size i)
  have enteredSource := source.aux (final := entered) (S6.ScanLine.LocalEffect.put (by simp))
  have readJ : machineRead entered.context entered.loans "j" = .ok (Val.nat .size i) :=
    read_put_scalar (source.view.params.locals "j" (by decide))
  have geometry := level_source_geometry source.view.ir.1 false
  have sourceBody : ScanLine.Prefix fullLayouts fullProgram clearLevelSource entered .normal (clearLevelScope a entered i) :=
    level_store_bool (field := "attributes") (fld := attributesField) (level_source_buffer enteredSource.view.params false)
      rfl (by have := stack.2.1; omega) geometry.1 geometry.2 (by decide) (by decide)
      (ExprPath.var readJ) (ExprPath.boolean (b := false)) rfl
  have shared := clear_level_shared (a := a) (i := i) enteredSource.view.heap
  have heap : Joint.Entry.heap t (clearLevelScope a entered i) := ⟨memory.trans shared.1,initialized.trans shared.2⟩
  have consumed : Inputs t [("consumed@5293",u64 a.n)] := by
    intro nv member; cases List.mem_singleton.mp member
    exact ctxAfter.facts.2.2.2.2.2.2.2.2.2 ("consumed@5293",u64 a.n) (by simp)
  have sourceAfter := enteredSource.store ctxAfter.current consumed heap
  exact ⟨t,clearLevelScope a entered i,path,todo,ctxAfter,sourceAfter,stackAfter,heldAfter,rangeAfter,sourceBody.to_path⟩

#print axioms clear_body_source_joint
end S6.LexSpans
