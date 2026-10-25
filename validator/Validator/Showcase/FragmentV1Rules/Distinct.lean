import Validator.Showcase.FragmentV1Rules.Locals

/-!
[inferred] Descriptor name uniqueness used when forwarding constant views.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — distinct descriptor identities.
-/
namespace Validator.Showcase.FragmentV1.Hoare
variable {xs : List Name} {bs : List Buffer} {b d : Buffer} {f : Frame}
  {name : Name} {base : Addr} {len : Nat}

theorem eraseDups_sublist (xs : List Name) : xs.eraseDups.Sublist xs := by
  match xs with
  | [] => exact .slnil
  | x :: xs =>
    rw [List.eraseDups_cons]
    exact .cons₂ x ((eraseDups_sublist _).trans List.filter_sublist)
termination_by xs.length
decreasing_by have := List.length_filter_le (fun b => !b == x) xs; simp only [List.length_cons]; omega

theorem eraseDups_nodup (xs : List Name) : xs.eraseDups.Nodup := by
  match xs with
  | [] => simp
  | x :: xs =>
    rw [List.eraseDups_cons,List.nodup_cons]
    refine ⟨?_,eraseDups_nodup _⟩
    simp
termination_by xs.length
decreasing_by have := List.length_filter_le (fun b => !b == x) xs; simp only [List.length_cons]; omega

theorem distinct_nodup (h : distinct xs = true) : xs.Nodup := by
  have hl : xs.eraseDups.length = xs.length := of_decide_eq_true h
  have he := (eraseDups_sublist xs).eq_of_length hl
  rw [← he]
  exact eraseDups_nodup xs

theorem nodup_distinct (h : List.Nodup xs) : distinct xs = true := by
  have he : xs.eraseDups = xs := by
    induction xs with
    | nil => rfl
    | cons x xs ih =>
      obtain ⟨hx,hxs⟩ := List.nodup_cons.mp h
      rw [List.eraseDups_cons]
      have hf : xs.filter (fun b => !b == x) = xs := List.filter_eq_self.mpr (by
        intro y hy
        have hne : y ≠ x := by intro he; subst y; exact hx hy
        simp [hne])
      rw [hf,ih hxs]
  simp [distinct,he]

theorem buffer_name_injective (h : (bs.map Buffer.name).Nodup)
    (hb : b ∈ bs) (hd : d ∈ bs) (hn : b.name = d.name) : b = d := by
  induction bs with
  | nil => simp at hb
  | cons x xs ih =>
    simp only [List.map_cons,List.nodup_cons,List.mem_map,forall_exists_index,
      and_imp,forall_apply_eq_imp_iff₂] at h
    simp only [List.mem_cons] at hb hd
    rcases hb with rfl | hb <;> rcases hd with rfl | hd
    · rfl
    · exact False.elim (h.1 ⟨d,hd,hn.symm⟩)
    · exact False.elim (h.1 ⟨b,hb,hn⟩)
    · exact ih h.2 hb hd

 theorem buffer_member (h : f.buffer name = .ok b) : b ∈ f.buffers := by
  unfold Frame.buffer at h
  cases he : f.buffers.find? (·.name == name) with
  | none => simp [he,Option.toExcept] at h
  | some d =>
    have hd : d = b := by simpa [he,Option.toExcept] using h
    subst d
    exact List.mem_of_find?_eq_some he

 theorem source_pool_names (source : f.buffer "b" = .ok ⟨"b","b",.source,base,len,"u8",false⟩)
    (hd : distinct (f.buffers.map (·.name)) = true) :
    ∀ b ∈ f.buffers.filter (·.role == .constant), b.name ≠ "b" := by
  intro b hb he
  obtain ⟨hb,hrole⟩ := List.mem_filter.mp hb
  have same := buffer_name_injective (distinct_nodup hd) hb (buffer_member source) he
  have hrole' : b.role = .constant := by cases hr : b.role <;> simp_all [BEq.beq,instBEqBufferRole.beq,BufferRole.ctorIdx]
  rw [same] at hrole'
  cases hrole'

 theorem member_eq_of_key {α β : Type} {xs : List α} {key : α → β} {x y : α}
    (h : (xs.map key).Nodup) (hx : x ∈ xs) (hy : y ∈ xs) (same : key x = key y) : x = y := by
  induction xs with
  | nil => simp at hx
  | cons a xs ih =>
    obtain ⟨ha,ht⟩ := List.nodup_cons.mp h
    simp only [List.mem_cons] at hx hy
    rcases hx with rfl | hx <;> rcases hy with rfl | hy
    · rfl
    · exact False.elim (ha (List.mem_map.mpr ⟨y,hy,same.symm⟩))
    · exact False.elim (ha (List.mem_map.mpr ⟨x,hx,same⟩))
    · exact ih ht hx hy

 theorem roots_coherent (roots : (f.bindings.map (·.root)).Nodup)
    (decls : (f.bindings.map (·.decl.root)).Nodup) (b d : Binding)
    (hb : b ∈ f.bindings) (hd : d ∈ f.bindings) : b.root = d.root ↔ b.decl.root = d.decl.root := by
  constructor
  · intro he; have same := member_eq_of_key roots hb hd he; rw [same]
  · intro he; have same := member_eq_of_key decls hb hd he; rw [same]

end Validator.Showcase.FragmentV1.Hoare
