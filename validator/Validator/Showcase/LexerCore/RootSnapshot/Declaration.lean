import Validator.Showcase.LexerCore.RootSnapshot.DeclarationPrep
import Validator.Showcase.LexerCore.RootSnapshot.DeclarationYes

/-! [inferred] Complete declaration conditional, including the skipped arm.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — branch-sensitive state and ledger at the snapshot boundary.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Hoare.Symbolic Structural
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem declaration_checked (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (s : LexState) (count indent begin finish : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count s.base)
    (ledger : Ledger a s count) (depthBound : s.depth ≤ s.base) (indentBound : indent ≤ a.n)
    (ordered : begin ≤ finish) (finishBound : finish ≤ a.n)
    (indentRead : Inputs c [("indent@6095",u64 indent)]) (coords : Inputs c (declArgsEnv begin finish)) :
    ∃ t after, Checked lexerS3 a declaration c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Current a t after count ∧
      IndentStack a t a.scratch count s.base ∧ Ledger a after count ∧
      after.nref=s.nref ∧ after.line=s.line ∧ after.base=s.base ∧ after.depth≤s.base ∧ Keeps postKeep c t := by
  let d := {c with todo := .branch declCond declYes .skip :: c.todo}
  obtain ⟨m,b,hp,ep,kp,rp,positive⟩ := declaration_prep_checked a helpers d s count indent begin finish
    (current_todo current _) indentBound ordered finishBound indentRead coords
  have cm := current_after_scalar current ep hp.immutable (Keeps.state kp)
  have sm := stack_after_pure ep stack
  have test : evalBool m.frame m.state declCond = .ok b := by
    have read := rp ("$shortCircuitResult120",.bool b) (by simp)
    change (m.frame.read m.state "$shortCircuitResult120" >>= Value.asBool) = .ok b
    rw [read]
    rfl
  let next := {m with todo := c.todo}
  have branch : ∃ t after, Checked lexerS3 a (if b then declYes else .skip) next .normal [] t ∧
      Effect LaserFragment.fn_935 next t (rootWrites a) ∧ Current a t after count ∧
      IndentStack a t a.scratch count s.base ∧ Ledger a after count ∧
      after.nref=s.nref ∧ after.line=s.line ∧ after.base=s.base ∧ after.depth≤s.base ∧ Keeps postKeep next t := by
    cases flag : b with
    | false =>
      refine ⟨next,s,?_,Split.effect_refl (Split.live_todo cm.2.1 _),current_todo cm _,sm,ledger,rfl,rfl,rfl,depthBound,Keeps.refl _ _⟩
      simpa only [flag,Bool.false_eq_true,↓reduceIte] using checked_skip lexerS3 a next
    | true =>
      have pos := positive flag
      obtain ⟨t,h,e,ct,st,k⟩ := declaration_yes_checked a helpers next s count (current_todo cm _) sm ledger pos
      exact ⟨t,resetState s,by simpa only [flag,↓reduceIte] using h,e,ct,st,
        ledger_reset ledger pos,rfl,rfl,rfl,by simp [resetState],k⟩
  obtain ⟨t,after,hb,eb,ct,st,lt,nref,line,base,depth,keepAfter⟩ := branch
  refine ⟨t,after,?_,(ep.weaken (fun _ h => False.elim h)).trans eb,ct,st,lt,nref,line,base,depth,?_⟩
  · rw [declaration_shape]
    exact checked_ite declCond hp test hb
  · intro name member
    exact (keepAfter name member).trans (kp name (List.mem_filter.mp member).1)

#print axioms declaration_checked
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
