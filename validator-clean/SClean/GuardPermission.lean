import SClean.DescriptorGeometry
import SClean.AccessComputations

/-!
[inferred] A positive field guard plus descriptor provenance supplies actual
named-region permission, including initialized reads and writable roles.
No inference from an unclassified machine DataSafe proposition is used.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — connect guarded IR addresses to exact entry regions.
-/
namespace SClean.GuardPermission
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem bytes_positive (ty : Ty) : 0 < ty.bytes := by
  cases ty with
  | bool => decide
  | int width sign kind => cases width <;> simp [Ty.bytes,Width.bits]
  | lane128 => decide

theorem field_fits (layout : Layout) (field : Field) (valid : layout.valid = true) (member : field ∈ layout.fields) :
    field.offset+field.ty.bytes ≤ layout.stride := by
  simp only [Layout.valid,Bool.and_eq_true] at valid
  have checked := List.all_eq_true.mp valid.1.1.2 field member
  simp only [Bool.and_eq_true,decide_eq_true_eq] at checked
  exact checked.2

theorem allowed (p : Program) (a : EntryInput) (memory : Mem) (contract : InputContract p a memory)
    (f : Frame) (s : State) (name fieldName : Name) (index : Expr) (write : Bool)
    (b : Buffer) (field : Field) (addr : Addr) (site : Site) (geometry : DescriptorGeometry.Geometry p a b)
    (access : accessAddress p f s name index fieldName write = .ok (b,field,addr,true)) :
    AccessAllowed p a s ⟨b.region,b.role,write,addr,field.ty.bytes,site⟩ := by
  obtain ⟨layout,width,bits,found,layoutFound,valid,fieldFound,evaluated,addrEq,accepted⟩ :=
    AccessComputations.parts p f s name fieldName index write b field addr access
  obtain ⟨region,regionMember,regionName,regionRole,regionBase,declared,declaredFound,extent,mutable⟩ := geometry
  have sameLayout := Except.ok.inj (declaredFound.symm.trans layoutFound)
  subst declared
  have fits := field_fits layout field valid (List.mem_of_find?_eq_some fieldFound)
  simp only [AccessComputations.checked,Bool.and_eq_true,decide_eq_true_eq] at accepted
  have indexBound := accepted.1.1.1.1
  have rawEnd := accepted.1.2
  have positive := bytes_positive field.ty
  have numeric : addr.toNat = b.base.toNat+bits.toNat*layout.stride+field.offset := by
    rw [addrEq]
    unfold AccessComputations.address
    rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]
  have multiple := Nat.mul_le_mul_right layout.stride (Nat.succ_le_of_lt indexBound)
  rw [Nat.succ_mul] at multiple
  refine ⟨region,regionMember,regionName,regionRole,(contract.2.2.2.2.2.2.1 region regionMember).1,?_,?_,?_⟩
  · rw [regionBase,numeric]
    omega
  · change addr.toNat+field.ty.bytes ≤ region.base.toNat+region.bytes
    rw [regionBase,numeric,←extent]
    omega
  · cases write with
    | false =>
      have initialized : initializedRange s addr field.ty.bytes = true := by
        rw [addrEq]
        simpa only [Bool.false_eq_true,↓reduceIte] using accepted.2
      intro byte bound
      exact List.all_eq_true.mp initialized byte (by simpa using bound)
    | true =>
      have permission := accepted.2
      simp only [↓reduceIte,Bool.and_eq_true,bne_iff_ne] at permission
      have sourceRole : b.role ≠ .source := by
        intro equal; rw [equal] at permission; cases permission.1.2
      have constantRole : b.role ≠ .constant := by
        intro equal; rw [equal] at permission; cases permission.2
      exact ⟨mutable sourceRole constantRole,by rw [regionRole]; exact sourceRole,by rw [regionRole]; exact constantRole⟩

#print axioms allowed
end SClean.GuardPermission
