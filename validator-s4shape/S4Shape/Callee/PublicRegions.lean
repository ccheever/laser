import S4Shape.Callee.MemorySafety

-- @ref LLP 0002.003#118-s4-the-route — public event transport retains caller storage while private frame and image placements differ.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
variable {q : Program} {fn : Function} {P : EntryInput → Config → Prop}
variable {i : Invocation q fn fn P}

theorem poolRegions_equal (interface : SameInterface q)
    (frozen : PoolsReady lexerS3 i.af i.frozen) :
    poolRegions lexerS3 i.af = poolRegions q i.av := by
  unfold poolRegions
  rw [interface.constants]
  have perPool : ∀ pool ∈ lexerS3.constants,
      ((i.af.pools.find? (·.name == pool.name)).map fun placement =>
        (⟨pool.name,.constant,placement.base,pool.bytes.length,pool.alignment,false⟩ : Region)) =
      ((i.av.pools.find? (·.name == pool.name)).map fun placement =>
        (⟨pool.name,.constant,placement.base,pool.bytes.length,pool.alignment,false⟩ : Region)) := by
    intro pool member
    obtain ⟨pf,foundF,bufferF,_⟩ := frozen pool member
    obtain ⟨pv,foundV,bufferV,_⟩ := i.pools pool (by simpa only [interface.constants] using member)
    have same := bufferF.symm.trans ((i.entries.constants pool member).trans bufferV)
    have base : pf.base = pv.base := congrArg Buffer.base (Except.ok.inj same)
    simp only [foundF,foundV,Option.map_some,base]
  have congrOn : ∀ (xs : List Constant) (f g : Constant → Option Region),
      (∀ pool ∈ xs, f pool = g pool) → xs.filterMap f = xs.filterMap g := by
    intro xs f g equal
    induction xs with
    | nil => rfl
    | cons pool xs ih =>
      simp only [List.filterMap_cons]
      rw [equal pool (by simp),ih (fun x member => equal x (by simp [member]))]
  exact congrOn _ _ _ perPool

theorem publicRegionsAgree_of_poolRegions (interface : SameInterface q)
    (pools : poolRegions lexerS3 i.af = poolRegions q i.av) : PublicRegionsAgree i := by
  intro region member role image
  have shared := i.same
  simp only [entryRegions,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member ⊢
  rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl) | pool
  · exact Or.inl (Or.inl (by simp only [interface.entry,shared.1,shared.2.2.2.2.1]))
  · exact Or.inl (Or.inr (Or.inl (by simp only [interface.entry,shared.2.1,shared.2.2.2.2.2.1])))
  · exact Or.inl (Or.inr (Or.inr (Or.inl (by simp only [interface.entry,shared.2.2.1]))))
  · exact Or.inl (Or.inr (Or.inr (Or.inr (Or.inl (by simp only [interface.entry,shared.2.2.2.1])))))
  · exact Or.inl (Or.inr (Or.inr (Or.inr (Or.inr (Or.inl (by simp only [interface.entry,shared.2.2.2.1]))))))
  · exact False.elim (role rfl)
  · exact False.elim (image rfl)
  · exact Or.inr (pools ▸ pool)

theorem publicRegionsAgree_of_pools (interface : SameInterface q)
    (frozen : PoolsReady lexerS3 i.af i.frozen) : PublicRegionsAgree i :=
  publicRegionsAgree_of_poolRegions interface (poolRegions_equal interface frozen)

theorem poolRegion_role (member : region ∈ poolRegions p a) : region.role = .constant := by
  obtain ⟨pool,_,mapped⟩ := List.mem_filterMap.mp member
  cases found : a.pools.find? (·.name == pool.name) with
  | none => simp only [found,Option.map_none] at mapped; cases mapped
  | some placement =>
    simp only [found,Option.map_some,Option.some.injEq] at mapped
    exact congrArg Region.role mapped.symm

theorem publicRegionFor_nonconstant (interface : SameInterface q)
    (nonconstant : kind ≠ .constant) : PublicRegionFor i name kind := by
  intro region member named typed role image
  have shared := i.same
  simp only [entryRegions,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member ⊢
  rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl) | pool
  · exact Or.inl (Or.inl (by simp only [interface.entry,shared.1,shared.2.2.2.2.1]))
  · exact Or.inl (Or.inr (Or.inl (by simp only [interface.entry,shared.2.1,shared.2.2.2.2.2.1])))
  · exact Or.inl (Or.inr (Or.inr (Or.inl (by simp only [interface.entry,shared.2.2.1]))))
  · exact Or.inl (Or.inr (Or.inr (Or.inr (Or.inl (by simp only [interface.entry,shared.2.2.2.1])))))
  · exact Or.inl (Or.inr (Or.inr (Or.inr (Or.inr (Or.inl (by simp only [interface.entry,shared.2.2.2.1]))))))
  · exact False.elim (role rfl)
  · exact False.elim (image rfl)
  · exact False.elim (nonconstant (typed.symm.trans (poolRegion_role pool)))

#print axioms poolRegions_equal
#print axioms publicRegionsAgree_of_pools
end S4Shape.Callee
