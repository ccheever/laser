import SDscan.Split.Quote.ReachedFuture
import SDscan.Split.Quote.CommonRegions

/-! [inferred] Actual source writes always target common bytes: machine
write permission excludes constant/image regions. This does not protect
particular private homes, which remain a separate provenance obligation.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — extract the strongest unconditional consequence of actual source data safety.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem store_access (instruction : Instr) (state : Arm64.State) (address : Addr) (bytes : Nat)
    (stored : (address,bytes) ∈ Arm64.Conformance.stores instruction state) :
    (⟨false,address,bytes⟩ : Lower.Access) ∈ Lower.accesses instruction state := by
  cases instruction <;> simp only [Arm64.Conformance.stores] at stored <;> try contradiction
  case memory load size rt base mode =>
    cases load <;> simp_all [Arm64.Conformance.stores,Lower.accesses]
  case pair load width rt rt2 base mode =>
    cases load <;> simp_all [Arm64.Conformance.stores,Lower.accesses]

theorem permitted_write_common (run : Run 2) (state : FragmentV1Machine.State)
    (reached : SourceReachable run state) (address : Addr) (bytes : Nat)
    (allowed : AccessAllowed state ⟨false,address,bytes⟩) :
    ∀ byte, byte < bytes → commonByte run.a (address+BitVec.ofNat 64 byte) := by
  obtain ⟨nowrap,region,member,_regionNoWrap,lower,upper,_writable,_nonSource,nonConstant⟩ := allowed
  dsimp only at nowrap lower upper
  have regions : state.entry.regions = entryRegions lexerS3 run.a := by rw [reached.entry run state]; rfl
  rw [regions] at member
  intro byte small
  apply region_common run region member nonConstant
  have numeric := Lower.add_toNat address byte (by omega)
  change region.base.toNat ≤ (address+BitVec.ofNat 64 byte).toNat ∧
    (address+BitVec.ofNat 64 byte).toNat < region.base.toNat+region.bytes
  rw [numeric]
  omega

theorem source_writes_common (run : Run 2) (state : FragmentV1Machine.State)
    (reached : SourceReachable run state) (i : Nat) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) :
    ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores (Dead.code i) state.machine →
      ∀ byte, byte < bytes → commonByte run.a (address+BitVec.ofNat 64 byte) := by
  intro address bytes stored
  have safe := reached_word_safe run state reached i bound pc
  exact permitted_write_common run state reached address bytes (safe.1 _ (store_access _ state.machine address bytes stored))

#print axioms source_writes_common
end SDscan.Split.Quote
