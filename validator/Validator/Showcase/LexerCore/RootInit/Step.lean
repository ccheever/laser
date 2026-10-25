import Validator.Showcase.LexerCore.RootInit.Initialize

/-!
[inferred] Owned prefix: RootInit/. Raw RootEntry only; initialize Level[0] and the actual header.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — independent root composition stage.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

theorem root_initialization (a : EntryInput) :
    InitializationCorrect a := by
  intro before ready
  rcases ready with ⟨_,m,input,entry⟩
  have canonical := Init.entry_config entry
  subst before
  obtain ⟨t,path,live,buffers,callers,reads,constants,levels,indent,todo⟩ :=
    Init.initialized a m input
  let h : Head := ⟨t,Init.zero,1,none⟩
  have bounded : Init.zero.Bounded a := by
    simp [Init.zero,LexState.Bounded]
  have tokens : TokenPrefix a t 0 := by
    refine ⟨Nat.zero_le _,?_,?_⟩
    · intro j hj; omega
    · intro i hi; omega
  have refusals : RefusalPrefix a t 0 := by
    refine ⟨by decide,?_,?_⟩
    · intro j hj; omega
    · intro i hi; omega
  have stack : IndentStack a t a.scratch 1 0 := by
    refine ⟨by decide,by decide,Nat.zero_le _,levels,indent,?_,?_,by decide⟩
    · intro i j hij hj; omega
    · change levelIndent t a.scratch 0 + 0 ≤ 0
      simp only [indent,Nat.add_zero,Nat.le_refl]
  have budget : RootBudget a Init.zero 1 := by
    refine ⟨Nat.zero_le _,by decide,?_,?_⟩
    · simp [Init.zero,pendingNewline]
    · exact ⟨by simp [Init.zero,pendingNewline],input.2.1⟩
  have root : RootInvariant a t Init.zero 1 :=
    ⟨buffers,bounded,by decide,by decide,by decide,by decide,reads,tokens,refusals,stack,budget⟩
  have reserve : RecoveryReserve Init.zero 1 := by intro _; decide
  refine ⟨h,path,?_,rfl,rfl,rfl⟩
  exact ⟨root,reserve,live,callers,constants,todo,Or.inl rfl⟩

#print axioms root_initialization
end Validator.Showcase.FragmentV1.Lexer.RootSplit
