import SClean.DemandSound
import SPromote.ContextMemory

/-!
[inferred] Unknown scalar accesses demand their actual address register;
stores also demand their payload. A demanded eight-byte load retains every
address-taken private word. These are consequences of the typed new demand
effect, rather than annotations supplied by Python.
-- @ref LLP 0002.003#34-producers — derive indirect memory data dependencies from actual instructions.
-/
namespace SClean.UnknownDemand
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Demand.proposal

theorem raw (row : Demand.Row) (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (nonframe : rn.val ≠ 6) :
    Demand.effects row (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) =
      some (SPromote.Static.normalize ⟨SPromote.Static.register (Recipe.reg rn) ++ [] ++
        (if load then (if size = .x ∧ row.out.contains (Recipe.reg rt).toNat then Demand.proposal.taken.map (100000+·) else [])
          else Demand.dataRegister (Recipe.reg rt)),if load then Demand.dataRegister (Recipe.reg rt) else []⟩) := by
  rcases rn with ⟨rn,bound⟩
  match rn with

  | 0 => cases size <;> cases load <;> rfl
  | 1 => cases size <;> cases load <;> rfl
  | 2 => cases size <;> cases load <;> rfl
  | 3 => cases size <;> cases load <;> rfl
  | 4 => cases size <;> cases load <;> rfl
  | 5 => cases size <;> cases load <;> rfl
  | 6 => exact False.elim (nonframe rfl)
  | 7 => cases size <;> cases load <;> rfl
  | 8 => cases size <;> cases load <;> rfl
  | 9 => cases size <;> cases load <;> rfl
  | 10 => cases size <;> cases load <;> rfl
  | 11 => cases size <;> cases load <;> rfl
  | 12 => cases size <;> cases load <;> rfl
  | 13 => cases size <;> cases load <;> rfl
  | 14 => cases size <;> cases load <;> rfl
  | 15 => cases size <;> cases load <;> rfl
  | 16 => cases size <;> cases load <;> rfl
  | 17 => cases size <;> cases load <;> rfl
  | 18 => cases size <;> cases load <;> rfl
  | 19 => cases size <;> cases load <;> rfl
  | 20 => cases size <;> cases load <;> rfl
  | 21 => cases size <;> cases load <;> rfl
  | 22 => cases size <;> cases load <;> rfl
  | 23 => cases size <;> cases load <;> rfl
  | 24 => cases size <;> cases load <;> rfl
  | 25 => cases size <;> cases load <;> rfl
  | 26 => cases size <;> cases load <;> rfl
  | 27 => cases size <;> cases load <;> rfl
  | 28 => cases size <;> cases load <;> rfl
  | 29 => cases size <;> cases load <;> rfl
  | 30 => cases size <;> cases load <;> rfl
  | n+31 => omega

theorem simplified (row : Demand.Row) (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (nonframe : rn.val ≠ 6) (ordinary : rt.val ≠ 30) :
    Demand.effects row (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) =
      some (SPromote.Static.normalize ⟨[rn.val] ++
        (if load then (if size = .x ∧ row.out.contains rt.val then Demand.proposal.taken.map (100000+·) else []) else [rt.val]),
        if load then [rt.val] else []⟩) := by
  rw [raw row load size rt rn offset nonframe]
  simp [Demand.dataRegister,SPromote.Static.register,Recipe.reg_toNat,rn.isLt,rt.isLt,ordinary]

theorem load (row : Demand.Row) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (nonframe : rn.val ≠ 6) (ordinary : rt.val ≠ 30)
    (valid : DemandSound.CheckedEffects row (.memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset offset))) :
    rn.val ∈ row.live ∧ (∀ q ∈ row.out, q ≠ rt.val → q ∈ row.live) ∧
      (size = .x → rt.val ∈ row.out → ∀ offset ∈ Demand.proposal.taken, 100000+offset ∈ row.live) := by
  have computed := valid.effect
  rw [simplified row true size rt rn offset nonframe ordinary] at computed
  have equal := Option.some.inj computed
  have definitions := congrArg SPromote.Static.Effects.definitions equal
  have uses := congrArg SPromote.Static.Effects.uses equal
  change (SPromote.Static.normalize _).definitions = row.definitions at definitions
  change (SPromote.Static.normalize _).uses = row.uses at uses
  have actualDefinitions : row.definitions = [rt.val] := by simpa [SPromote.Static.normalize,SPromote.Static.ordered,SPromote.Static.insert] using definitions.symm
  refine ⟨valid.uses _ ?_,?_,?_⟩
  · rw [←uses]
    simp
  · intro q member untouched
    exact (valid.carry q member).resolve_left (by simpa only [actualDefinitions,List.mem_singleton] using untouched)
  · intro scalar demanded location member
    apply valid.uses
    rw [←uses]
    have live : row.out.contains rt.val = true := List.contains_iff_mem.mpr demanded
    simp only [scalar,live,true_and,↓reduceIte,SPromote.SummarySound.mem_normalize_uses,List.mem_append]
    exact Or.inr (List.mem_map.mpr ⟨location,member,rfl⟩)

theorem store (row : Demand.Row) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (nonframe : rn.val ≠ 6) (ordinary : rt.val ≠ 30)
    (valid : DemandSound.CheckedEffects row (.memory false size (Recipe.reg rt) (Recipe.reg rn) (.offset offset))) :
    rn.val ∈ row.live ∧ rt.val ∈ row.live ∧ ∀ q ∈ row.out, q ∈ row.live := by
  have computed := valid.effect
  rw [simplified row false size rt rn offset nonframe ordinary] at computed
  have equal := Option.some.inj computed
  have definitions := congrArg SPromote.Static.Effects.definitions equal
  have uses := congrArg SPromote.Static.Effects.uses equal
  dsimp only at uses definitions
  have noDefinitions : row.definitions = [] := definitions.symm
  refine ⟨valid.uses _ ?_,valid.uses _ ?_,?_⟩
  · rw [←uses]; simp
  · rw [←uses]; simp
  · intro q member
    exact (valid.carry q member).resolve_left (by rw [noDefinitions]; simp)

#print axioms load
#print axioms store
end SClean.UnknownDemand
