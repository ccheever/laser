import SInline.Sites
import SInline.Environments

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — direct aliases and prefixed private names must not collide.
namespace SInline.Sites
open Validator Showcase.FragmentV1

private theorem lookup_member {pairs : List (Name × Name)} (found : pairs.lookup n = some v) :
    (n,v) ∈ pairs := by
  obtain ⟨before,after,rfl,_⟩ := List.lookup_eq_some_iff.mp found
  exact List.mem_append_right _ (by simp)

theorem prefix_injective (stem : String) : Function.Injective (stem++·) := by
  intro n m equal
  apply String.toList_injective
  have lists := congrArg String.toList equal
  simp only [String.toList_append] at lists
  exact List.append_cancel_left lists

theorem alias_name_injective (pairs : List (Name × Name)) (stem : String)
    (unique : ∀ n m v, (n,v) ∈ pairs → (m,v) ∈ pairs → n = m)
    (separate : ∀ n v, (n,v) ∈ pairs → ∀ suffix, v ≠ stem++suffix) :
    Function.Injective (fun n => (pairs.lookup n).getD (stem++n)) := by
  intro n m equal
  cases hn : pairs.lookup n with
  | none =>
    cases hm : pairs.lookup m with
    | none =>
      simp only [hn,hm,Option.getD_none] at equal
      exact prefix_injective stem equal
    | some v =>
      simp only [hn,hm,Option.getD_none,Option.getD_some] at equal
      exact False.elim (separate m v (lookup_member hm) n equal.symm)
  | some v =>
    cases hm : pairs.lookup m with
    | none =>
      simp only [hn,hm,Option.getD_none,Option.getD_some] at equal
      exact False.elim (separate n v (lookup_member hn) m equal)
    | some w =>
      simp only [hn,hm,Option.getD_some] at equal
      subst w
      exact unique n m v (lookup_member hn) (lookup_member hm)

theorem distinct_initial (stem value : String) (head : stem.toList ≠ [])
    (different : value.toList.head? ≠ stem.toList.head?) :
    ∀ suffix, value ≠ stem++suffix := by
  intro suffix equal
  apply different
  have lists := congrArg (fun s : String => s.toList.head?) equal
  rw [String.toList_append] at lists
  cases h : stem.toList with
  | nil => exact False.elim (head h)
  | cons c cs => simpa only [h,List.cons_append,List.head?_cons] using lists

theorem unique_values (pairs : List (Name × Name)) (unique : (pairs.map Prod.snd).Nodup) :
    ∀ n m v, (n,v) ∈ pairs → (m,v) ∈ pairs → n = m := by
  induction pairs with
  | nil => simp
  | cons pair pairs ih =>
    rcases pair with ⟨key,value⟩
    obtain ⟨fresh,unique⟩ := List.nodup_cons.mp unique
    intro n m v left right
    rcases List.mem_cons.mp left with equal | left
    · cases equal
      rcases List.mem_cons.mp right with equal | right
      · cases equal; rfl
      · exact False.elim (fresh (List.mem_map.mpr ⟨(m,value),right,rfl⟩))
    · rcases List.mem_cons.mp right with equal | right
      · cases equal
        exact False.elim (fresh (List.mem_map.mpr ⟨(n,value),left,rfl⟩))
      · exact ih unique n m v left right

theorem Plan.injective (p : Plan) (unique : (p.aliases.map Prod.snd).Nodup)
    (head : p.privatePrefix.toList ≠ [])
    (separate : ∀ pair ∈ p.aliases, pair.2.toList.head? ≠ p.privatePrefix.toList.head?) :
    Function.Injective p.name := by
  apply alias_name_injective p.aliases p.privatePrefix (unique_values _ unique)
  intro n v member
  exact distinct_initial p.privatePrefix v head (separate (n,v) member)

theorem Plan.writable (p : Plan) (sourceReadonly targetReadonly : List Name)
    (aliases : ∀ pair ∈ p.aliases, pair.1 ∈ sourceReadonly ∨ pair.2 ∉ targetReadonly)
    (separate : ∀ value ∈ targetReadonly, ∀ suffix, value ≠ p.privatePrefix++suffix) :
    ∀ n, n ∉ sourceReadonly → p.name n ∉ targetReadonly := by
  intro n writable member
  cases found : p.aliases.lookup n with
  | none =>
    have actual : p.name n = p.privatePrefix++n := by simp only [Plan.name,found,Option.getD_none]
    exact separate _ member n actual
  | some value =>
    have actual : p.name n = value := by simp only [Plan.name,found,Option.getD_some]
    rcases aliases (n,value) (lookup_member found) with readOnlyAlias | distinct
    · exact writable readOnlyAlias
    · exact distinct (actual ▸ member)

theorem distinct_take (stem value : String) (count : Nat) (bound : count ≤ stem.toList.length)
    (different : value.toList.take count ≠ stem.toList.take count) :
    ∀ suffix, value ≠ stem++suffix := by
  intro suffix equal
  apply different
  have lists := congrArg (fun s : String => s.toList.take count) equal
  rw [String.toList_append,List.take_append_of_le_length bound] at lists
  exact lists

theorem Plan.buffer_identity (p : Plan) (same : ∀ pair ∈ p.buffers, pair.1 = pair.2) :
    p.buffer = id := by
  funext n
  cases found : p.buffers.lookup n with
  | none => simp only [Plan.buffer,found,Option.getD_none,id_eq]
  | some value =>
    have equal := same (n,value) (lookup_member found)
    simpa only [Plan.buffer,found,Option.getD_some,id_eq] using equal.symm

#print axioms alias_name_injective
end SInline.Sites
