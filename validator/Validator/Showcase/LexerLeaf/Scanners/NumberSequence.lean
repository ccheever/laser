import Validator.Showcase.LexerLeaf.Scanners.NumberLoopRule

/-!
[inferred] Continuation-independent assertions compose the frozen sequence association exactly.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — numeric phase composition without changing frozen IR.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

abbrev NumericPost := Flow → Frame → State → List Caller → Prop

def numberHasLoop : Stmt → Bool
  | .seq l r => numberHasLoop l || numberHasLoop r
  | .ite p _ y n => numberHasLoop p || numberHasLoop y || numberHasLoop n
  | .while .. => true
  | _ => false

def numberAtomWP (a : EntryInput) (stmt : Stmt) (post : NumericPost) (f : Frame) (st : State) (callers : List Caller) : Prop :=
  ∀ todo, ∃ (flow : Flow) (t : Config), Checked lexerS3 a stmt ⟨st,f,todo,callers⟩ flow.exit flow.values t ∧
    post flow t.frame t.state t.callers

def numberWP (a : EntryInput) (stmt : Stmt) (post : NumericPost) : Frame → State → List Caller → Prop :=
  match stmt with
  | .seq left right => if numberHasLoop (.seq left right) then
      numberWP a left (fun flow f st callers => match flow with
        | .normal => numberWP a right post f st callers
        | .returned vs => post (.returned vs) f st callers
        | .breakLoop => post .breakLoop f st callers
        | .continueLoop => post .continueLoop f st callers)
    else numberAtomWP a (.seq left right) post
  | _ => numberAtomWP a stmt post

 theorem number_wp_sound (stmt : Stmt) (post : NumericPost) (c : Config)
    (h : numberWP a stmt post c.frame c.state c.callers) :
    ∃ (flow : Flow) (t : Config), Checked lexerS3 a stmt c flow.exit flow.values t ∧ post flow t.frame t.state t.callers := by
  induction stmt generalizing post c with
  | seq left right ihl ihr =>
    unfold numberWP at h
    split at h
    · obtain ⟨flow,middle,hleft,hpost⟩ := ihl _ {c with todo := .stmt right :: c.todo} h
      cases flow with
      | normal =>
        obtain ⟨out,t,hright,post⟩ := ihr post {middle with todo := c.todo} hpost
        exact ⟨out,t,checked_seq hleft hright,post⟩
      | returned vs => exact ⟨.returned vs,middle,checked_seq_exit hleft (by intro h; cases h),hpost⟩
      | breakLoop => exact ⟨.breakLoop,middle,checked_seq_exit hleft (by intro h; cases h),hpost⟩
      | continueLoop => exact ⟨.continueLoop,middle,checked_seq_exit hleft (by intro h; cases h),hpost⟩
    · exact h c.todo
  | _ => exact h c.todo

 theorem number_wp_atom (stmt : Stmt) (post : NumericPost)
    (isAtom : numberHasLoop stmt = false ∨ ∀ l r, stmt ≠ .seq l r)
    (total : numberAtomWP a stmt post f st callers) : numberWP a stmt post f st callers := by
  cases stmt <;> try exact total
  case seq l r =>
    rcases isAtom with h | h
    · simp only [numberWP,h,Bool.false_eq_true,↓reduceIte]; exact total
    · exact False.elim (h l r rfl)

#print axioms number_wp_sound
end Validator.Showcase.FragmentV1.Lexer.Scanners
