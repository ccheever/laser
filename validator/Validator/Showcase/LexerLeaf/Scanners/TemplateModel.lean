import Validator.Showcase.LexerLeaf.Scanners.TemplateDepths

/-!
[inferred] The model charges active frames and brace depths to consumed source bytes.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — finite scratch capacity and u32 depth arithmetic.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
variable {start limit cursor frames next delta : Nat} {model : Depths} {depth value : BitVec 32}

def TemplateModel (start limit cursor frames : Nat) (model : Depths) : Prop :=
  start+1 ≤ cursor ∧ cursor ≤ limit+1 ∧ 1 ≤ frames ∧ frames ≤ limit-start ∧ frames ≤ cursor-start ∧
    ActiveDepths model frames ∧ DepthBound model (cursor-start) ∧ model 0 = some 0

theorem template_model_initial (h : start < limit) : TemplateModel start limit (start+1) 1 (setDepth noDepths 0 0) := by
  refine ⟨by omega,by omega,by omega,by omega,by omega,?_,?_,by simp [setDepth]⟩
  · intro j hj
    have he : j = 0 := by omega
    subst j
    exact ⟨0,by simp [setDepth]⟩
  · exact (noDepths_bound _).update (by simp)

theorem TemplateModel.advance (h : TemplateModel start limit cursor frames model) (lo : cursor ≤ next) (hi : next ≤ limit+1) :
    TemplateModel start limit next frames model := by
  have hs := h.1
  have hf := h.2.2.2.2.1
  exact ⟨by omega,hi,h.2.2.1,h.2.2.2.1,by omega,h.2.2.2.2.2.1,h.2.2.2.2.2.2.1.mono (by omega),h.2.2.2.2.2.2.2⟩

theorem TemplateModel.pop (h : TemplateModel start limit cursor frames model) (positive : 1 < frames)
    (lo : cursor ≤ next) (hi : next ≤ limit+1) : TemplateModel start limit next (frames-1) model := by
  have a := h.advance lo hi
  exact ⟨a.1,a.2.1,by omega,by have hh := a.2.2.2.1; omega,by have hh := a.2.2.2.2.1; omega,
    a.2.2.2.2.2.1.mono (by omega),a.2.2.2.2.2.2⟩

theorem TemplateModel.push (h : TemplateModel start limit cursor frames model) (more : cursor < limit)
    (lo : cursor+1 ≤ next) (hi : next ≤ limit+1) (depthBound : depth.toNat ≤ next-start) :
    TemplateModel start limit next (frames+1) (setDepth model frames depth) := by
  have hs := h.1
  have hf := h.2.2.2.2.1
  have hp := h.2.2.1
  refine ⟨by omega,hi,by omega,by have hh := h.2.2.2.2.1; omega,by have hh := h.2.2.2.2.1; omega,
    h.2.2.2.2.2.1.push,(h.2.2.2.2.2.2.1.mono (by omega)).update depthBound,?_⟩
  have positive := h.2.2.1
  simpa only [setDepth,show (0 : Nat) ≠ frames from by omega,↓reduceIte] using h.2.2.2.2.2.2.2

theorem TemplateModel.top_positive (h : TemplateModel start limit cursor frames model)
    (known : model (frames-1) = some depth) (nonzero : depth ≠ 0) : 1 < frames := by
  have positive := h.2.2.1
  have root := h.2.2.2.2.2.2.2
  by_cases hn : 1 < frames
  · exact hn
  apply False.elim
  have he : frames-1 = 0 := by omega
  rw [he,root] at known
  have hd : depth = 0 := by simpa using known.symm
  exact nonzero hd

theorem TemplateModel.store (h : TemplateModel start limit cursor frames model)
    (positive : 1 < frames) (lo : cursor ≤ next) (hi : next ≤ limit+1) (bound : value.toNat ≤ next-start) :
    TemplateModel start limit next frames (setDepth model (frames-1) value) := by
  have a := h.advance lo hi
  refine ⟨a.1,a.2.1,a.2.2.1,a.2.2.2.1,a.2.2.2.2.1,?_,a.2.2.2.2.2.2.1.update bound,?_⟩
  · intro j hj
    by_cases same : j = frames-1
    · exact ⟨value,by simp [setDepth,same]⟩
    · obtain ⟨old,hold⟩ := a.2.2.2.2.2.1 j hj
      exact ⟨old,by simp [setDepth,same,hold]⟩
  · simpa only [setDepth,show (0 : Nat) ≠ frames-1 from by omega,↓reduceIte] using a.2.2.2.2.2.2.2

#print axioms TemplateModel.push
end Validator.Showcase.FragmentV1.Lexer.Scanners
