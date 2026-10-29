import SClean.GuardPermission
import Validator.Showcase.FragmentV1Hoare

/-!
[inferred] Byte and initialized-byte agreement is stated over named entry
regions, rather than over all addresses outside an instruction prefix. This
is the relation needed when two canonical pools live at different addresses.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain exact region extents in memory transport.
-/
namespace SClean.RegionMemory
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def EqualOn (domain : Addr → Prop) (source target : State) : Prop :=
  ∀ address, domain address → source.mem address = target.mem address ∧ source.initialized address = target.initialized address

def Public (p : Program) (a : EntryInput) (address : Addr) : Prop :=
  ∃ region ∈ entryRegions p a, region.role ≠ .constant ∧ region.Contains address

theorem initialized_range (domain : Addr → Prop) (source target : State) (equal : EqualOn domain source target)
    (address : Addr) (bytes : Nat) (inside : ∀ i, i < bytes → domain (address+BitVec.ofNat 64 i)) :
    initializedRange source address bytes = initializedRange target address bytes := by
  unfold initializedRange
  apply Bool.eq_iff_iff.mpr
  constructor
  · intro checked
    apply List.all_eq_true.mpr
    intro i member
    rw [←(equal _ (inside i (List.mem_range.mp member))).2]
    exact List.all_eq_true.mp checked i member
  · intro checked
    apply List.all_eq_true.mpr
    intro i member
    rw [(equal _ (inside i (List.mem_range.mp member))).2]
    exact List.all_eq_true.mp checked i member

theorem read (domain : Addr → Prop) (source target : State) (equal : EqualOn domain source target)
    (address : Addr) (bytes : Nat) (inside : ∀ i, i < bytes → domain (address+BitVec.ofNat 64 i)) :
    source.mem.readLE address bytes = target.mem.readLE address bytes := by
  apply Lower.readLE_congr
  intro i bound
  exact (equal _ (inside i bound)).1

theorem region_range (region : Region) (address : Addr) (bytes : Nat)
    (nowrap : region.NoWrap) (lower : region.base.toNat ≤ address.toNat)
    (upper : address.toNat+bytes ≤ region.base.toNat+region.bytes) (i : Nat) (bound : i < bytes) :
    region.Contains (address+BitVec.ofNat 64 i) := by
  have numeric := Lower.add_toNat address i (by dsimp [Region.NoWrap] at nowrap; omega)
  change region.base.toNat ≤ _ ∧ _ < region.base.toNat+region.bytes
  rw [numeric]
  omega

theorem allowed_public (p : Program) (a : EntryInput) (state : State) (event : Access)
    (allowed : AccessAllowed p a state event) (role : event.role ≠ .constant) :
    ∀ i, i < event.bytes → Public p a (event.addr+BitVec.ofNat 64 i) := by
  obtain ⟨region,member,name,regionRole,nowrap,lower,upper,_⟩ := allowed
  intro i bound
  exact ⟨region,member,by rw [regionRole]; exact role,region_range region event.addr event.bytes nowrap lower upper i bound⟩

theorem field_read (domain : Addr → Prop) (source target : State) (equal : EqualOn domain source target)
    (address : Addr) (ty : Ty) (inside : ∀ i, i < ty.bytes → domain (address+BitVec.ofNat 64 i)) :
    ty.read source.mem address = ty.read target.mem address := by
  have bytes := read domain source target equal address ty.bytes inside
  cases ty with
  | bool =>
    have byte := (equal address (by simpa using inside 0 (by decide))).1
    simp only [Ty.read,byte]
  | int width sign kind => simpa only [Ty.read,Ty.bytes] using congrArg (fun bits => Value.bits width (bits.setWidth width.bits)) bytes
  | lane128 => simpa only [Ty.read,Ty.bytes] using congrArg Value.lane128 bytes

#print axioms initialized_range
#print axioms field_read
end SClean.RegionMemory
