import SPromote.BorrowedFacts

/-!
[inferred] Region coverage and the checked byte/borrowed-word relation transfer
source access permission and initialized reads to the target.
-- @ref LLP 0002.003#118-s4-the-route — preserve actual data safety without trusting a preview run.
-/
namespace SPromote.SafetyTransfer
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def Regions (source target : FragmentV1Machine.State) : Prop :=
  ∀ region ∈ source.entry.regions, ∃ other ∈ target.entry.regions,
    other.NoWrap ∧ other.base.toNat ≤ region.base.toNat ∧
    region.base.toNat+region.bytes ≤ other.base.toNat+other.bytes ∧
    other.role = region.role ∧ (region.writable = true → other.writable = true)

theorem reads (frame code host : Addr) (context index : Nat) (source target : FragmentV1Machine.State)
    (related : Boundary.Related frame code host context index source target) (event : Lower.Access)
    (classified : AccessClass.Classified frame code Context.proposal.taken event)
    (initialized : ∀ byte, byte < event.bytes → source.initialized (event.addr+BitVec.ofNat 64 byte) = true) :
    ∀ byte, byte < event.bytes → target.initialized (event.addr+BitVec.ofNat 64 byte) = true := by
  rcases classified with data | ⟨bytes,offset,member,address⟩
  · exact AccessClass.initialized_data frame code host context index source target related event.addr event.bytes data initialized
  · rw [bytes,address] at initialized ⊢
    exact BorrowedFacts.initialized frame code host context index source target related offset member
      |> fun transfer byte bound => transfer byte bound (initialized byte bound)

theorem access (frame code host : Addr) (context index : Nat) (source target : FragmentV1Machine.State)
    (related : Boundary.Related frame code host context index source target) (regions : Regions source target)
    (event : Lower.Access) (allowed : FragmentV1Machine.AccessAllowed source event)
    (classified : AccessClass.Classified frame code Context.proposal.taken event) :
    FragmentV1Machine.AccessAllowed target event := by
  obtain ⟨nowrap,region,member,_sourceNoWrap,lower,upper,permission⟩ := allowed
  obtain ⟨other,otherMember,otherNoWrap,start,stop,role,writable⟩ := regions region member
  refine ⟨nowrap,other,otherMember,otherNoWrap,by omega,by omega,?_⟩
  cases load : event.load with
  | true =>
    simp only [load,ite_true] at permission ⊢
    exact reads frame code host context index source target related event classified permission
  | false =>
    simp only [load,Bool.false_eq_true,ite_false] at permission ⊢
    exact ⟨writable permission.1,role ▸ permission.2.1,role ▸ permission.2.2⟩

#print axioms access
end SPromote.SafetyTransfer
