import Validator.Showcase.LexerLeaf.Scanners.TemplatePaths
import Validator.Showcase.LexerLeaf.Scanners.TemplateEscape

/-!
[inferred] Exhaustive byte/depth cases preserve the charged frame model or return a bounded result.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — outer template progress.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput} {snapshot : Mem} {start limit scratch slots frames cursor : Nat} {model : Depths}

def TemplateFlowPost (start limit oldCursor scratch : Nat) (out : Env × Depths) (flow : Flow) : Prop :=
  (∃ finish, flow = .returned [.bool true,u64 finish] ∧ start < finish ∧ finish ≤ limit) ∨
    flow = .returned [.bool false,u64 0] ∨
    ∃ next count, (flow = .normal ∨ flow = .continueLoop) ∧ TemplateKnown out.1 start limit scratch count next ∧
      TemplateModel start limit next count out.2 ∧ oldCursor < next

theorem template_next_result
    (run : ∃ env, templateExec a snapshot start limit scratch slots (quoteEnv start limit scratch frames cursor,model) templateBodyCode =
      .ok ((env,newModel),flow) ∧ TemplateKnown env start limit scratch newFrames newCursor)
    (inv : TemplateModel start limit newCursor newFrames newModel) (more : cursor < newCursor)
    (normal : flow = .normal ∨ flow = .continueLoop) :
    ∃ out flow, templateExec a snapshot start limit scratch slots (quoteEnv start limit scratch frames cursor,model) templateBodyCode =
      .ok (out,flow) ∧ TemplateFlowPost start limit cursor scratch out flow := by
  obtain ⟨env,exec,known⟩ := run
  exact ⟨(env,newModel),flow,exec,Or.inr (Or.inr ⟨newCursor,newFrames,normal,known,inv,more⟩)⟩

theorem template_body_progress (bounds : TemplatePathBounds a start limit scratch slots frames cursor)
    (inv : TemplateModel start limit cursor frames model) :
    ∃ out flow, templateExec a snapshot start limit scratch slots (quoteEnv start limit scratch frames cursor,model) templateBodyCode =
      .ok (out,flow) ∧ TemplateFlowPost start limit cursor scratch out flow := by
  have hn := bounds.1
  have hs := bounds.2.1
  have hc := bounds.2.2.1
  have hl := bounds.2.2.2.1
  have hframes := bounds.2.2.2.2.1
  by_cases escape : byteAt a snapshot cursor = 92
  · exact template_next_result (template_escape a snapshot start limit scratch slots frames cursor model hn hc hl escape)
      (inv.advance (by omega) (by omega)) (by omega) (Or.inr rfl)
  obtain ⟨depth,known⟩ := inv.2.2.2.2.2.1 (frames-1) (by omega)
  have hdepth := inv.2.2.2.2.2.2.1 (frames-1) depth known
  have knownNat : model (frames-1) = some (BitVec.ofNat 32 depth.toNat) := by
    simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using known
  by_cases zero : depth = 0
  · subst depth
    by_cases tick : byteAt a snapshot cursor = 96
    · by_cases many : 1 < frames
      · exact template_next_result (template_path_pop a snapshot start limit scratch slots frames cursor model bounds known tick many)
          (inv.pop many (by omega) (by omega)) (by omega) (Or.inl rfl)
      · have one : frames = 1 := by omega
        obtain ⟨env,run⟩ := template_path_close a snapshot start limit scratch slots frames cursor model bounds known tick one
        exact ⟨(env,model),_,run,Or.inl ⟨cursor+1,rfl,by omega,by omega⟩⟩
    · by_cases dollar : byteAt a snapshot cursor = 36
      · by_cases look : byteAt a snapshot (cursor+1) = 123
        · exact template_next_result (template_path_dollarpush a snapshot start limit scratch slots frames cursor model bounds known dollar look)
            (inv.push hc (by omega) (by omega) (by simp; omega)) (by omega) (Or.inl rfl)
        · exact template_next_result (template_path_dollarplain a snapshot start limit scratch slots frames cursor model bounds known dollar look)
            (inv.advance (by omega) (by omega)) (by omega) (Or.inl rfl)
      · exact template_next_result (template_path_zeroplain a snapshot start limit scratch slots frames cursor model bounds known escape tick dollar)
          (inv.advance (by omega) (by omega)) (by omega) (Or.inl rfl)
  · have positive : 1 < frames := inv.top_positive known zero
    have hd : 1 ≤ depth.toNat := by
      have hne : depth.toNat ≠ 0 := by intro h; exact zero (BitVec.eq_of_toNat_eq h)
      omega
    by_cases brace : byteAt a snapshot cursor = 123
    · have db : (BitVec.ofNat 32 (depth.toNat+1)).toNat ≤ cursor+1-start := by
        simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show depth.toNat+1 < 2^32 by omega)]
        omega
      exact template_next_result (template_path_braceup a snapshot start limit scratch slots frames cursor model depth.toNat bounds knownNat brace hd hdepth)
        (inv.store positive (by omega) (by omega) db) (by omega) (Or.inl rfl)
    · by_cases close : byteAt a snapshot cursor = 125
      · by_cases one : depth.toNat = 1
        · have knownOne : model (frames-1) = some 1 := by
            have he : BitVec.ofNat 32 depth.toNat = (1 : BitVec 32) := by rw [one]; rfl
            exact knownNat.trans (congrArg some he)
          exact template_next_result (template_path_bracepop a snapshot start limit scratch slots frames cursor model bounds knownOne close)
            (inv.pop positive (by omega) (by omega)) (by omega) (Or.inl rfl)
        · have db : (BitVec.ofNat 32 (depth.toNat-1)).toNat ≤ cursor+1-start := by
            simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show depth.toNat-1 < 2^32 by omega)]
            omega
          exact template_next_result (template_path_bracedown a snapshot start limit scratch slots frames cursor model depth.toNat bounds knownNat close (by omega) hdepth)
            (inv.store positive (by omega) (by omega) db) (by omega) (Or.inl rfl)
      · by_cases tick : byteAt a snapshot cursor = 96
        · exact template_next_result (template_path_tickpush a snapshot start limit scratch slots frames cursor model depth.toNat bounds knownNat tick hd hdepth)
            (inv.push hc (by omega) (by omega) (by simp)) (by omega) (Or.inl rfl)
        · by_cases quote : byteAt a snapshot cursor = 34
          · by_cases more : quoteEnd a snapshot limit (cursor+1) < limit
            · have qb := quote_end_bounds a snapshot limit (cursor+1) (by omega)
              exact template_next_result (template_path_quotenext a snapshot start limit scratch slots frames cursor model depth.toNat bounds knownNat quote hd hdepth more)
                (inv.advance (by omega) (by omega)) (by omega) (Or.inl rfl)
            · obtain ⟨env,run⟩ := template_path_quotenone a snapshot start limit scratch slots frames cursor model depth.toNat bounds knownNat quote hd hdepth (by omega)
              exact ⟨(env,model),_,run,Or.inr (Or.inl rfl)⟩
          · exact template_next_result (template_path_depthplain a snapshot start limit scratch slots frames cursor model depth.toNat bounds knownNat escape brace close tick quote hd hdepth)
              (inv.advance (by omega) (by omega)) (by omega) (Or.inl rfl)

#print axioms template_body_progress
end Validator.Showcase.FragmentV1.Lexer.Scanners
