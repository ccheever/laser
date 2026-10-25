import Validator.Lower.FragmentV1.Simulation.Contracts
import Validator.Lower.FragmentV1.Fields

/-!
[inferred] Public-memory transport at statement evaluation points. The source
access log supplies extent, permission and initialized-byte obligations for
the identical word access, using DataRel after expression evaluation.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — transport checked source accesses to encoded field recipes.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem public_access_bytes {p : Program} {image : Image} {a : EntryInput} {ir : Config}
    {s : FragmentV1Machine.State} (h : DataRel p image a ir s)
    {event : Showcase.FragmentV1.Access} (allowed : AccessAllowed p a ir.state event)
    (nonprivate : event.role ≠ .frames) :
    ∀ i, i < event.bytes →
      s.machine.mem (event.addr + BitVec.ofNat 64 i) = ir.state.mem (event.addr + BitVec.ofNat 64 i) ∧
      s.initialized (event.addr + BitVec.ofNat 64 i) = ir.state.initialized (event.addr + BitVec.ofNat 64 i) := by
  obtain ⟨pc, related⟩ := h
  obtain ⟨region, hm, _, hr, nowrap, lower, upper, _⟩ := allowed
  have hrole : region.role ≠ .frames := by rw [hr]; exact nonprivate
  intro i hi
  have inside : region.Contains (event.addr + BitVec.ofNat 64 i) := by
    have hn : event.addr.toNat + i < 2^64 := by dsimp [Showcase.FragmentV1.Region.NoWrap] at nowrap; omega
    rw [Showcase.FragmentV1.Region.Contains, Lower.add_toNat event.addr i (by omega)]
    omega
  exact ⟨related.publicMemory region hm hrole _ inside,
    related.publicInitialized region hm hrole _ inside⟩

theorem source_access_machine {p : Program} {image : Image} {a : EntryInput} {ir : Config}
    {s : FragmentV1Machine.State} (h : DataRel p image a ir s)
    {event : Showcase.FragmentV1.Access} (allowed : AccessAllowed p a ir.state event)
    (nonprivate : event.role ≠ .frames) :
    FragmentV1Machine.AccessAllowed s ⟨!event.write, event.addr, event.bytes⟩ := by
  obtain ⟨pc, related⟩ := h
  have bytes := public_access_bytes ⟨pc, related⟩ allowed nonprivate
  obtain ⟨region, hm, _, _, nowrap, lower, upper, permission⟩ := allowed
  have nonwrapAccess : event.addr.toNat + event.bytes ≤ 2^64 := by
    dsimp [Showcase.FragmentV1.Region.NoWrap] at nowrap
    omega
  refine ⟨nonwrapAccess, region, ?_, nowrap, lower, upper, ?_⟩
  · rw [show s.entry.regions = entryRegions p a from related.snapshot.2]
    exact hm
  · cases hw : event.write with
    | false =>
      simp only [hw, Bool.not_false, Bool.false_eq_true, ite_false, ite_true] at permission ⊢
      intro i hi
      exact ((bytes i hi).2).trans (permission i hi)
    | true => simpa [hw] using permission

theorem ty_read_congr (ty : Ty) (m n : Mem) (addr : Addr)
    (h : ∀ i, i < ty.bytes → m (addr + BitVec.ofNat 64 i) = n (addr + BitVec.ofNat 64 i)) :
    ty.read m addr = ty.read n addr := by
  cases ty with
  | bool =>
    have he : m addr = n addr := by simpa using h 0 (by decide)
    simp only [Ty.read, he]
  | int width sign kind =>
    have he := Lower.readLE_congr m n addr (width.bits/8) h
    simp only [Ty.read, he]
  | lane128 =>
    have he := Lower.readLE_congr m n addr 16 h
    simp only [Ty.read, he]

theorem fieldLoad_source_value {p : Program} {image : Image} {a : EntryInput} {ir : Config}
    {s : FragmentV1Machine.State} (h : DataRel p image a ir s)
    (ty : Ty) (addr : Addr) (region : Name) (role : BufferRole) (site : Site)
    (allowed : AccessAllowed p a ir.state ⟨region, role, false, addr, ty.bytes, site⟩)
    (nonprivate : role ≠ .frames) (scalar : ty ≠ .lane128) (address : s.machine.x 0 = addr) :
    (Lower.execList (Recipe.fieldLoad ty) s.machine).x 0 =
      valueBits (ty.read ir.state.mem addr) := by
  rw [Recipe.fieldLoad_value ty s.machine scalar, address]
  apply congrArg valueBits
  apply ty_read_congr
  intro i hi
  exact (public_access_bytes h allowed nonprivate i hi).1

/-- Equal stores preserve any existing pointwise public-memory agreement,
even though the private parts of the two memories differ. -/
theorem writeLE_congr_at (m n : Mem) (base : Addr) (bytes : Nat) (value : BitVec (8*bytes))
    (addr : Addr) (h : m addr = n addr) :
    (m.writeLE base bytes value) addr = (n.writeLE base bytes value) addr := by
  induction bytes generalizing m n base with
  | zero => exact h
  | succ bytes ih =>
    simp only [Mem.writeLE]
    apply ih
    split <;> simp_all

theorem value_write_congr_at (value : Value) (m n : Mem) (base addr : Addr)
    (h : m addr = n addr) : value.write m base addr = value.write n base addr := by
  cases value <;> exact writeLE_congr_at m n base _ _ addr h

#print axioms source_access_machine
#print axioms fieldLoad_source_value
#print axioms value_write_congr_at
end Validator.Lower.FragmentV1.Simulation.Statements
