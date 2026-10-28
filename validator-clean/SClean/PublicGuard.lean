import SClean.RegionMemory

/-!
[inferred] A public field guard reads initialization bits only after geometric
bounds hold. The bits outside named regions may differ freely, which permits
fresh reference-image placement and distinct canonical pools.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transport complete access guards over region-restricted memory equality.
-/
namespace SClean.PublicGuard
open Validator Showcase.FragmentV1 Lower.FragmentV1 SClean.AccessComputations
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def guardPrefix (b : Buffer) (layout : Layout) (field : Field) (index : Nat) : Bool :=
  index < b.length && b.base.toNat+b.length*layout.stride ≤ 2^64 &&
    b.base.toNat%layout.alignment == 0 && b.base.toNat+index*layout.stride+field.offset+field.ty.bytes ≤ 2^64

theorem range (p : Program) (a : EntryInput) (b : Buffer) (layout : Layout) (field : Field) (index : Nat)
    (geometry : DescriptorGeometry.Geometry p a b) (role : b.role ≠ .constant)
    (layoutEq : p.layout b.layout = .ok layout) (valid : layout.valid = true) (member : field ∈ layout.fields)
    (accepted : guardPrefix b layout field index = true) :
    ∀ i, i < field.ty.bytes → RegionMemory.Public p a (address b layout field index+BitVec.ofNat 64 i) := by
  obtain ⟨region,regionMember,name,regionRole,regionBase,declared,declaredFound,extent,_⟩ := geometry
  have sameLayout := Except.ok.inj (declaredFound.symm.trans layoutEq)
  subst declared
  have fits := GuardPermission.field_fits layout field valid member
  have positive := GuardPermission.bytes_positive field.ty
  simp only [guardPrefix,Bool.and_eq_true,decide_eq_true_eq] at accepted
  have bounded := accepted.1.1.1
  have multiple := Nat.mul_le_mul_right layout.stride (Nat.succ_le_of_lt bounded)
  rw [Nat.succ_mul] at multiple
  have numeric : (address b layout field index).toNat = b.base.toNat+index*layout.stride+field.offset := by
    unfold address
    rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]
  intro i bound
  refine ⟨region,regionMember,by rw [regionRole]; exact role,?_⟩
  apply RegionMemory.region_range region (address b layout field index) field.ty.bytes
  · change region.base.toNat+region.bytes ≤ 2^64
    rw [regionBase,←extent]
    exact accepted.1.1.2
  · rw [regionBase,numeric]; omega
  · rw [regionBase,numeric,←extent]; omega
  · exact bound

theorem checked_equal (p : Program) (a : EntryInput) (b : Buffer) (layout : Layout) (field : Field) (index : Nat)
    (source target : State) (equal : RegionMemory.EqualOn (RegionMemory.Public p a) source target)
    (geometry : DescriptorGeometry.Geometry p a b) (role : b.role ≠ .constant)
    (layoutEq : p.layout b.layout = .ok layout) (valid : layout.valid = true) (member : field ∈ layout.fields) (write : Bool) :
    checked b layout field index source write = checked b layout field index target write := by
  change (guardPrefix b layout field index && _) = (guardPrefix b layout field index && _)
  cases bound : guardPrefix b layout field index with
  | false => rfl
  | true =>
    cases write with
    | true => rfl
    | false =>
      have initialized := RegionMemory.initialized_range (RegionMemory.Public p a) source target equal _ _
        (range p a b layout field index geometry role layoutEq valid member bound)
      simp only [initialized]

#print axioms range
#print axioms checked_equal
end SClean.PublicGuard
