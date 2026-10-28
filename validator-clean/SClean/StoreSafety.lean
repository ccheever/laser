import SClean.ReferenceContract

/-!
[inferred] A permitted source store cannot use a readonly image/pool region.
Its region therefore belongs to the six identical caller regions, and the
same concrete store event is permitted at the cleaned caller. This argument
does not attempt to classify arbitrary source reads.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transfer actual write permission across fresh source placement.
-/
namespace SClean.StoreSafety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem allowed (a : EntryInput) (base : Nat) (source target : FragmentV1Machine.State) (event : Lower.Access)
    (sourceRegions : source.entry.regions = entryRegions lexerS3 (ReferenceEntry.input a base))
    (targetRegions : target.entry.regions = entryRegions lexerS3 a)
    (store : event.load = false) (allowed : FragmentV1Machine.AccessAllowed source event) :
    FragmentV1Machine.AccessAllowed target event := by
  obtain ⟨nowrap,region,member,regionNoWrap,lower,upper,permission⟩ := allowed
  simp only [store,Bool.false_eq_true,↓reduceIte] at permission
  rw [sourceRegions,ReferenceContract.split] at member
  have fixed : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a := by
    rcases List.mem_append.mp member with common | special
    · exact common
    · simp only [List.mem_cons,List.not_mem_nil,or_false] at special
      rcases special with rfl | rfl <;> cases permission.1
  refine ⟨nowrap,region,?_,regionNoWrap,lower,upper,?_⟩
  · rw [targetRegions]
    exact ReferenceContract.fixed_member a region fixed
  · simpa only [store,Bool.false_eq_true,↓reduceIte] using permission

theorem scalar (a : EntryInput) (baseAddress : Nat) (source target : FragmentV1Machine.State)
    (sourceRegions : source.entry.regions = entryRegions lexerS3 (ReferenceEntry.input a baseAddress))
    (targetRegions : target.entry.regions = entryRegions lexerS3 a)
    (size : Arm64.Size) (input addressBase : Fin 31) (offset : Addr)
    (address : source.machine.x addressBase = target.machine.x addressBase)
    (sourceSafe : ∀ event ∈ Lower.accesses (.memory false size (Recipe.reg input) (Recipe.reg addressBase) (.offset offset)) source.machine,
      FragmentV1Machine.AccessAllowed source event) :
    ∀ event ∈ Lower.accesses (.memory false size (Recipe.reg input) (Recipe.reg addressBase) (.offset offset)) target.machine,
      FragmentV1Machine.AccessAllowed target event := by
  intro event member
  have accesses : Lower.accesses (.memory false size (Recipe.reg input) (Recipe.reg addressBase) (.offset offset)) source.machine =
      Lower.accesses (.memory false size (Recipe.reg input) (Recipe.reg addressBase) (.offset offset)) target.machine := by
    simp only [Lower.accesses,Arm64.address,Recipe.read_reg,address]
  have sourceMember : event ∈ Lower.accesses (.memory false size (Recipe.reg input) (Recipe.reg addressBase) (.offset offset)) source.machine := accesses ▸ member
  have store : event.load = false := by
    simpa only [Lower.accesses,List.mem_singleton] using congrArg Lower.Access.load (List.mem_singleton.mp member)
  exact allowed a baseAddress source target event sourceRegions targetRegions store (sourceSafe event sourceMember)

#print axioms allowed
#print axioms scalar
end SClean.StoreSafety
