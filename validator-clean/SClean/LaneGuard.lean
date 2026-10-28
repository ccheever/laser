import SClean.LocalAccess

/-!
[inferred] Lane guards use a byte offset and check all sixteen bytes. Their
initialization tests may be transported only inside the named descriptor's
extent, as for scalar field guards.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain whole-lane bounds in IR pool relocation.
-/
namespace SClean.LaneGuard
open Validator Showcase.FragmentV1 Lower.FragmentV1 AccessComputations
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def address (b : Buffer) (offset : Nat) : Addr := BitVec.ofNat 64 (b.base.toNat+offset)

def geometric (b : Buffer) (layout : Layout) (offset : Nat) : Bool :=
  offset+16 ≤ b.length*layout.stride && b.base.toNat+b.length*layout.stride ≤ 2^64 &&
    b.base.toNat+offset+16 ≤ 2^64 && b.base.toNat%layout.alignment == 0

def checked (b : Buffer) (layout : Layout) (offset : Nat) (state : State) (write : Bool) : Bool :=
  geometric b layout offset && (if write then b.writable && b.role != .source && b.role != .constant
    else initializedRange state (address b offset) 16)

theorem range (p : Program) (a : EntryInput) (b : Buffer) (layout : Layout) (offset : Nat)
    (geometry : DescriptorGeometry.Geometry p a b) (role : b.role ≠ .constant)
    (layoutEq : p.layout b.layout = .ok layout) (accepted : geometric b layout offset = true) :
    ∀ i, i < 16 → RegionMemory.Public p a (address b offset+BitVec.ofNat 64 i) := by
  obtain ⟨region,regionMember,name,regionRole,regionBase,declared,declaredFound,extent,_⟩ := geometry
  have sameLayout := Except.ok.inj (declaredFound.symm.trans layoutEq)
  subst declared
  simp only [geometric,Bool.and_eq_true,decide_eq_true_eq] at accepted
  have numeric : (address b offset).toNat = b.base.toNat+offset := by
    unfold address
    rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]
  intro i bound
  refine ⟨region,regionMember,by rw [regionRole]; exact role,?_⟩
  apply RegionMemory.region_range region (address b offset) 16
  · change region.base.toNat+region.bytes ≤ 2^64
    rw [regionBase,←extent]
    exact accepted.1.1.2
  · rw [regionBase,numeric]; omega
  · rw [regionBase,numeric,←extent]; omega
  · exact bound

theorem public_equal (p : Program) (a : EntryInput) (b : Buffer) (layout : Layout) (offset : Nat)
    (source target : State) (equal : RegionMemory.EqualOn (RegionMemory.Public p a) source target)
    (geometry : DescriptorGeometry.Geometry p a b) (role : b.role ≠ .constant)
    (layoutEq : p.layout b.layout = .ok layout) (write : Bool) :
    checked b layout offset source write = checked b layout offset target write := by
  unfold checked
  cases bound : geometric b layout offset with
  | false => rfl
  | true =>
    cases write with
    | true => rfl
    | false =>
      have initialized := RegionMemory.initialized_range (RegionMemory.Public p a) source target equal _ _
        (range p a b layout offset geometry role layoutEq bound)
      simp only [initialized]

theorem pool_initialized (b : Buffer) (state : State) (offset : Nat) (bound : offset+16 ≤ 309)
    (initialized : ∀ i, i < 309 → initializedRange state (b.base+BitVec.ofNat 64 i) 1 = true) :
    initializedRange state (address b offset) 16 = true := by
  apply List.all_eq_true.mpr
  intro i member
  have bounded := List.mem_range.mp member
  have byte := initialized (offset+i) (by omega)
  simp only [initializedRange,List.range_one,List.all_cons,List.all_nil,Bool.and_true,BitVec.ofNat_zero,BitVec.add_zero] at byte
  simpa only [address,BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq,BitVec.add_assoc] using byte

theorem pool_checked (b : Buffer) (state : State) (offset : Nat) (write : Bool)
    (role : b.role = .constant) (length : b.length = 309) (nowrap : b.base.toNat+309 ≤ 2^64)
    (initialized : ∀ i, i < 309 → initializedRange state (b.base+BitVec.ofNat 64 i) 1 = true) :
    checked b sourceLayout offset state write = (decide (offset+16 ≤ 309) && !write) := by
  unfold checked geometric
  rw [length]
  by_cases bound : offset+16 ≤ 309
  · have endBound : b.base.toNat+offset+16 ≤ 2^64 := by omega
    have init := pool_initialized b state offset bound initialized
    cases write <;> simp [sourceLayout,role,bound,nowrap,endBound,init,Nat.mod_one,show (BufferRole.constant != BufferRole.constant) = false from rfl,show (BufferRole.constant != BufferRole.source) = true from rfl]
  · simp [sourceLayout,bound]

#print axioms public_equal
#print axioms pool_checked
end SClean.LaneGuard
