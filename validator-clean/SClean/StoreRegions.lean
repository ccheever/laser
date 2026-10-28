import SClean.PoolGuard
import Validator.Showcase.FragmentV1Rules.StoreMemory
import SPromote.PrivateMemory

/-!
[inferred] Common IR stores preserve region-restricted byte agreement. The
original entry contract supplies immutable-region separation even after the
mutable bytes have changed, so a current whole-input contract is unnecessary.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve public equality and canonical pool bytes through typed stores.
-/
namespace SClean.StoreRegions
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem value_write (domain : Addr → Prop) (source target : Mem)
    (equal : ∀ address, domain address → source address = target address) (value : Value) (address : Addr) :
    ∀ x, domain x → (value.write source address) x = (value.write target address) x := by
  cases value with
  | bool bit => exact SPromote.PrivateMemory.common_store domain source target equal address 1 (if bit then 1 else 0)
  | bits width bits => exact SPromote.PrivateMemory.common_store domain source target equal address (width.bits/8) (bits.setWidth (8*(width.bits/8)))
  | lane128 bits => exact SPromote.PrivateMemory.common_store domain source target equal address 16 bits

theorem stored_equal (domain : Addr → Prop) (source target : State) (equal : RegionMemory.EqualOn domain source target)
    (buffer : Buffer) (field : Field) (address : Addr) (value : Value) (site : Site) :
    RegionMemory.EqualOn domain (Hoare.storedState source buffer field address value site)
      (Hoare.storedState target buffer field address value site) := by
  intro x member
  constructor
  · exact value_write domain source.mem target.mem (fun q found => (equal q found).1) value address x member
  · simp only [Hoare.storedState,recordAccess,State.markInitialized,(equal x member).2]

theorem readonly (p : Program) (a : EntryInput) (memory : Mem) (contract : InputContract p a memory)
    (frame : Frame) (state : State) (name fieldName : Name) (index : Expr)
    (buffer : Buffer) (field : Field) (address : Addr) (value : Value) (site : Site)
    (geometry : DescriptorGeometry.Geometry p a buffer)
    (access : accessAddress p frame state name index fieldName true = .ok (buffer,field,address,true))
    (typed : field.ty.accepts value = true) :
    ImmutablePreserved p a state.mem (Hoare.storedState state buffer field address value site).mem :=
  Hoare.store_immutable_of_allowed p a state buffer field address value site contract.2.2.2.2.2.2.2.1
    (GuardPermission.allowed p a memory contract frame state name fieldName index true buffer field address site geometry access) typed

#print axioms stored_equal
#print axioms readonly
end SClean.StoreRegions
