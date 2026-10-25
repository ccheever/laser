import Validator.Showcase.LexerLeaf.Simple.MemoryCommon

/-!+[inferred] A maximal alphanumeric prefix exists and is unique independently
of any execution hypothesis. Its chosen endpoint is only proof-side data.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact maximal-prefix keyword test.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple

def Alpha (a : EntryInput) (m : Mem) (i : Nat) : Prop :=
  letterByte (byteAt a m i) = true ∨ digitByte (byteAt a m i) = true

def MaximalAlpha (a : EntryInput) (m : Mem) (start limit finish : Nat) : Prop :=
  start ≤ finish ∧ finish ≤ limit ∧
  (∀ j, start ≤ j → j < finish → Alpha a m j) ∧
  (finish < limit → ¬ Alpha a m finish)

variable {a : EntryInput} {m : Mem} {start limit x y : Nat}

theorem maximalAlpha_unique (h : MaximalAlpha a m start limit x)
    (k : MaximalAlpha a m start limit y) : x = y := by
  have hxl := h.2.1
  have hyl := k.2.1
  by_cases hxy : x < y
  · exact False.elim ((h.2.2.2 (by omega)) (k.2.2.1 x h.1 hxy))
  · by_cases hyx : y < x
    · exact False.elim ((k.2.2.2 (by omega)) (h.2.2.1 y k.1 hyx))
    · omega

theorem maximalAlpha_exists (a : EntryInput) (m : Mem) (start limit : Nat) (h : start ≤ limit) :
    ∃ finish, MaximalAlpha a m start limit finish := by
  classical
  suffices ∀ n start limit, limit-start = n → start ≤ limit → ∃ finish, MaximalAlpha a m start limit finish by
    exact this (limit-start) start limit rfl h
  intro n
  induction n using Nat.strongRecOn with
  | ind n ih =>
    intro start limit hlen hle
    by_cases hlt : start < limit
    · by_cases halpha : Alpha a m start
      · obtain ⟨finish,hf⟩ := ih (limit-(start+1)) (by omega) (start+1) limit rfl (by omega)
        have hflo := hf.1
        refine ⟨finish,by omega,hf.2.1,?_,hf.2.2.2⟩
        intro j hlo hhi
        by_cases he : j = start
        · subst j; exact halpha
        · exact hf.2.2.1 j (by omega) hhi
      · exact ⟨start,Nat.le_refl _,hle,(by intro j hlo hhi; omega),fun _ => halpha⟩
    · exact ⟨start,Nat.le_refl _,hle,(by intro j hlo hhi; omega),(by intro hlt; omega)⟩

noncomputable def declarationEnd (a : EntryInput) (m : Mem) (start limit : Nat) : Nat :=
  if h : start ≤ limit then Classical.choose (maximalAlpha_exists a m start limit h) else start

theorem declarationEnd_spec (h : start ≤ limit) :
    MaximalAlpha a m start limit (declarationEnd a m start limit) := by
  unfold declarationEnd
  rw [dif_pos h]
  exact Classical.choose_spec (maximalAlpha_exists a m start limit h)

theorem declarationAt_iff (h : start ≤ limit) : DeclarationAt a m start limit ↔
    slice a m start (declarationEnd a m start limit) ∈
      [ascii "component",ascii "font",ascii "shape",ascii "style",ascii "fn",ascii "test"] := by
  have maximal := declarationEnd_spec (a := a) (m := m) h
  constructor
  · rintro ⟨finish,hlo,hhi,interior,boundary,member⟩
    have hmax : MaximalAlpha a m start limit finish := by
      refine ⟨hlo,hhi,interior,?_⟩
      intro hlt halpha
      have hb := boundary hlt
      rcases halpha with halpha | halpha <;> simp_all
    have he := maximalAlpha_unique hmax maximal
    simpa only [he] using member
  · intro member
    refine ⟨_,maximal.1,maximal.2.1,maximal.2.2.1,?_,member⟩
    intro hlt
    have hb := maximal.2.2.2 hlt
    simpa only [Alpha,not_or,Bool.not_eq_true] using hb

#print axioms declarationEnd_spec
end Validator.Showcase.FragmentV1.Lexer.Simple
