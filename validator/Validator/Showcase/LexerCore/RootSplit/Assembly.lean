import Validator.Showcase.LexerCore.RootSplit.Contracts

/-!+[inferred] Root composition with explicit stage parameters. The well-founded
induction closes here; no stage can assume root totality or another stage.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — finite source-path assembly and actual root completion.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit
open Hoare Hoare.CoreRules

theorem line_step (a : EntryInput)
    (physical : PhysicalCorrect a) (snapshot : SnapshotCorrect a)
    (indentScan : IndentationScanCorrect a) (recovery : RecoveryCorrect a)
    (structural : StructuralCorrect a) (h : Head) (inv : HeaderInv a h) :
    ∃ c, Path a h.c c ∧ Progressed a h.s.base c := by
  obtain ⟨c,front,result⟩ := physical h inv
  rcases result with complete | ⟨l,header,lineReady⟩
  · exact ⟨c,front,complete⟩
  · obtain ⟨t,s,depth,copied,saved⟩ := snapshot c l lineReady
    obtain ⟨u,after,count,refusal,badCol,scanned,ready⟩ := indentScan t l s depth saved
    have next : ∃ v, Path a u v ∧ Progressed a l.header.s.base v := by
      by_cases zero : refusal = 0
      · exact structural u l after count depth refusal badCol ready zero
      · exact recovery u l after count depth refusal badCol ready zero
    obtain ⟨v,finished,progress⟩ := next
    exact ⟨v,front.trans (copied.trans (scanned.trans finished)),by simpa only [header] using progress⟩

theorem outer_assembled (a : EntryInput)
    (physical : PhysicalCorrect a) (snapshot : SnapshotCorrect a)
    (indentScan : IndentationScanCorrect a) (recovery : RecoveryCorrect a)
    (structural : StructuralCorrect a) :
    ∀ h, HeaderInv a h → ∃ t, Path a h.c t ∧ Exited a t := by
  suffices ∀ rank h, a.n-h.s.base = rank → HeaderInv a h →
      ∃ t, Path a h.c t ∧ Exited a t by
    intro h inv; exact this _ h rfl inv
  intro rank
  induction rank using Nat.strongRecOn with
  | ind rank ih =>
    intro h rankEq inv
    obtain ⟨c,path,progress⟩ := line_step a physical snapshot indentScan recovery structural h inv
    rcases progress with exited | ⟨next,nextInv,same,advanced⟩
    · exact ⟨c,path,exited⟩
    · have bounded : next.s.base ≤ a.n := nextInv.1.2.1.2.2.2.2.1
      have decrease : a.n-next.s.base < rank := by omega
      obtain ⟨t,rest,exited⟩ := ih (a.n-next.s.base) decrease next rfl nextInv
      exact ⟨t,path.trans (by simpa only [same] using rest),exited⟩

theorem lex_spans_of_stages (a : EntryInput)
    (initialization : InitializationCorrect a) (physical : PhysicalCorrect a)
    (snapshot : SnapshotCorrect a) (indentScan : IndentationScanCorrect a)
    (recovery : RecoveryCorrect a) (structural : StructuralCorrect a)
    (eof : EofCorrect a) (observation : ObservationCorrect a) : lex_spans_contract a := by
  intro before c pre
  rcases pre with ⟨function,callers,entry⟩
  rcases entry with ⟨same,entry⟩
  subst c
  obtain ⟨h,init,inv,base,count,previous⟩ := initialization before ⟨rfl,entry⟩
  obtain ⟨t,loop,exited⟩ := outer_assembled a physical snapshot indentScan recovery structural h inv
  obtain ⟨u,finish,ready⟩ := eof t exited
  have path := init.trans (loop.trans finish)
  obtain ⟨fuel,result,run,post,safe,immutable⟩ := observation before u ready path.effect
  exact ⟨path.count+fuel,result,(path.steps.run_eq fuel).trans run,post,
    access_safe_append path.steps path.safe safe,immutable_trans path.immutable immutable⟩

#print axioms outer_assembled
#print axioms lex_spans_of_stages
end Validator.Showcase.FragmentV1.Lexer.RootSplit
