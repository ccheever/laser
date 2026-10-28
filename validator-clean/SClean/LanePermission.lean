import SClean.LaneAccess

/-!
[inferred] A successful lane guard supplies permission and initialization for
all sixteen bytes in the actual descriptor's entry region.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — derive whole-lane safety from actual interpreter checks.
-/
namespace SClean.LanePermission
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem allowed (p : Program) (a : EntryInput) (memory : Mem) (contract : InputContract p a memory)
    (f : Frame) (state : State) (name : Name) (offset : Expr) (write : Bool) (b : Buffer) (addr : Addr) (site : Site)
    (geometry : DescriptorGeometry.Geometry p a b)
    (accessed : laneAddress p f state name offset write = .ok (b,addr,true)) :
    AccessAllowed p a state ⟨b.region,b.role,write,addr,16,site⟩ := by
  obtain ⟨layout,index,found,layoutFound,valid,addressEq,accepted⟩ := LaneAccess.parts p f state name offset write b addr accessed
  obtain ⟨region,member,nameEq,roleEq,baseEq,declared,declaredFound,extent,mutable⟩ := geometry
  have sameLayout := Except.ok.inj (declaredFound.symm.trans layoutFound)
  subst declared
  simp only [LaneGuard.checked,Bool.and_eq_true] at accepted
  have geometric := accepted.1
  simp only [LaneGuard.geometric,Bool.and_eq_true,decide_eq_true_eq] at geometric
  have numeric : addr.toNat = b.base.toNat+index := by
    rw [addressEq]
    unfold LaneGuard.address
    rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]
  refine ⟨region,member,nameEq,roleEq,(contract.2.2.2.2.2.2.1 region member).1,?_,?_,?_⟩
  · rw [baseEq,numeric]; omega
  · change addr.toNat+16 ≤ region.base.toNat+region.bytes
    rw [baseEq,numeric,←extent]; omega
  · cases write with
    | false =>
      have initialized : initializedRange state addr 16 = true := by
        rw [addressEq]
        simpa only [Bool.false_eq_true,↓reduceIte] using accepted.2
      intro i bound
      exact List.all_eq_true.mp initialized i (by simpa using bound)
    | true =>
      have permission := accepted.2
      simp only [↓reduceIte,Bool.and_eq_true] at permission
      have sourceRole : b.role ≠ .source := by intro same; rw [same] at permission; cases permission.1.2
      have constantRole : b.role ≠ .constant := by intro same; rw [same] at permission; cases permission.2
      exact ⟨mutable sourceRole constantRole,by rw [roleEq]; exact sourceRole,by rw [roleEq]; exact constantRole⟩

#print axioms allowed
end SClean.LanePermission
