import Validator.Showcase.LexerCore.Rules.Paths

/-!
[inferred] Name uniqueness and descriptor lookup facts used when preparing calls.
These lemmas apply to arbitrary FragmentV1 frames and lists.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — explicit borrowed descriptors and disjoint names.
-/
namespace Validator.Showcase.FragmentV1.Hoare.CoreRules

private theorem eraseDups_sublist (xs : List Name) : xs.eraseDups.Sublist xs := by
  cases xs with
  | nil => exact .refl _
  | cons x xs =>
    rw [List.eraseDups_cons]
    exact .cons_cons x ((eraseDups_sublist (xs.filter (fun y => !(y == x)))).trans
      List.filter_sublist)
termination_by xs.length
 decreasing_by
  have := List.length_filter_le (fun y => !(y == x)) xs
  simp only [List.length_cons]
  omega

private theorem nodup_eraseDups (xs : List Name) : xs.eraseDups.Nodup := by
  cases xs with
  | nil => exact .nil
  | cons x xs =>
    rw [List.eraseDups_cons, List.nodup_cons]
    constructor
    · intro h
      have hm := List.mem_filter.mp (List.mem_eraseDups.mp h)
      simpa using hm.2
    · exact nodup_eraseDups _
termination_by xs.length
 decreasing_by
  have := List.length_filter_le (fun y => !(y == x)) xs
  simp only [List.length_cons]
  omega

 theorem nodup_of_distinct (h : distinct xs = true) : xs.Nodup := by
  have len : xs.eraseDups.length = xs.length := by simpa only [distinct, beq_iff_eq] using h
  have eq : xs.eraseDups = xs := (eraseDups_sublist xs).eq_of_length len
  rw [← eq]
  exact nodup_eraseDups xs

 theorem distinct_of_nodup (h : xs.Nodup) : distinct xs = true := by
  have eq : xs.eraseDups = xs := by
    induction xs with
    | nil => rfl
    | cons x xs ih =>
      have hx := List.nodup_cons.mp h
      rw [List.eraseDups_cons]
      have filt : xs.filter (fun y => !(y == x)) = xs := by
        apply List.filter_eq_self.mpr
        intro y hy
        simp only [Bool.not_eq_true', beq_eq_false_iff_ne]
        intro eq
        subst y
        exact hx.1 hy
      rw [filt, ih hx.2]
  simp only [distinct, eq, beq_self_eq_true]

 theorem name_injective {xs : List α} {name : α → Name}
    (unique : (xs.map name).Nodup) (hx : x ∈ xs) (hy : y ∈ xs)
    (same : name x = name y) : x = y := by
  induction xs with
  | nil => simp at hx
  | cons z zs ih =>
    simp only [List.map_cons, List.nodup_cons] at unique
    rcases List.mem_cons.mp hx with rfl | hxt
    · rcases List.mem_cons.mp hy with rfl | hy
      · rfl
      · exact False.elim (unique.1 (List.mem_map.mpr ⟨y, hy, same.symm⟩))
    · rcases List.mem_cons.mp hy with rfl | hy
      · exact False.elim (unique.1 (List.mem_map.mpr ⟨x, hxt, same⟩))
      · exact ih unique.2 hxt hy

variable {f : Frame} {b : Buffer} {n : Name}

 theorem buffer_member (h : f.buffer n = .ok b) : b ∈ f.buffers := by
  unfold Frame.buffer at h
  cases he : f.buffers.find? (·.name == n) with
  | none => simp [he, Option.toExcept] at h
  | some d =>
    simp [he, Option.toExcept] at h
    subst d
    exact List.mem_of_find?_eq_some he

 theorem buffer_name (h : f.buffer n = .ok b) : b.name = n := by
  unfold Frame.buffer at h
  cases he : f.buffers.find? (·.name == n) with
  | none => simp [he, Option.toExcept] at h
  | some d =>
    simp [he, Option.toExcept] at h
    subst d
    exact of_decide_eq_true (@List.find?_some Buffer (fun b => b.name == n) b f.buffers he)

 theorem buffer_of_mem (h : (f.buffers.map (·.name)).Nodup)
    (hb : b ∈ f.buffers) : f.buffer b.name = .ok b := by
  have helper : ∀ (xs : List Buffer), (xs.map (·.name)).Nodup →
      b ∈ xs → xs.find? (·.name == b.name) = some b := by
    intro xs
    induction xs with
    | nil => simp
    | cons x xs ih =>
      simp only [List.map_cons, List.nodup_cons, List.mem_cons]
      rintro ⟨head,tail⟩ (rfl | member)
      · simp
      · have ne : x.name ≠ b.name := by
          intro he
          exact head (List.mem_map.mpr ⟨b,member,he.symm⟩)
        simp [ne, ih tail member]
  have find := helper f.buffers h hb

  unfold Frame.buffer
  simp [find, Option.toExcept]

end Validator.Showcase.FragmentV1.Hoare.CoreRules
