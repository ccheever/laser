import SDscan.Split.InlineIdent.Origins.MemoryClass
import SDscan.Split.InlineIdent.Replay.Memory

/-! [inferred] Ordinary scalar loads compare bytes in the retained replay domain.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transport the actual prior-layer read provenance alongside frame classification.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_shaped_read_domain (old : SShape.Run) (head tail : List Instr)
    (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (ordinary : rt.toNat ≠ 30) (nonframe : rn.toNat ≠ 6)
    (notNewline : Instr.memory true size rt rn mode ≠ .memory true .b 0 1 (.reg 13 .uxtx 0))
    (split : old.shaped = head++.memory true size rt rn mode::tail) :
    ∀ byte, byte < size.bytes →
      ReplayRetained old.a ((Arm64.address (Word.execute head old.target).machine rn mode).1+BitVec.ofNat 64 byte) := by
  obtain ⟨witness⟩ := shaped_memory_witness old head tail true size rt rn mode nonframe notNewline split
  have history : SShape.Split.Control.History old (.memory true size rt rn mode::witness.rest) witness.source := by
    simpa only [witness.actual] using witness.history
  have domain := SShape.Split.Control.history_read_domain old witness.rest witness.source size rt rn mode history ordinary
  have addresses := SShape.Split.Control.memory_address_equal old witness.index witness.source
    (Word.execute head old.target) witness.heap witness.normal witness.ordinary true size rt rn mode witness.actual
  rw [addresses] at domain
  have classified := shaped_memory_class old head tail true size rt rn mode ordinary nonframe notNewline split
  have outside := replay_classified_outside old.a _ _ old.entry.frameNoWrap classified
  intro byte bound
  refine ⟨?_,?_⟩
  · rcases domain byte bound with ordinary | pool
    · exact Or.inl ordinary.1
    · exact Or.inr pool
  · intro offset member k kBound
    simpa only [BitVec.ofNat_add,BitVec.add_assoc] using outside byte bound offset member k kBound

theorem replay_access_transfer (source target : FragmentV1Machine.State) (access : Lower.Access)
    (regions : source.entry.regions = target.entry.regions)
    (initialized : access.load = true → ∀ byte, byte < access.bytes →
      source.initialized (access.addr+BitVec.ofNat 64 byte) = target.initialized (access.addr+BitVec.ofNat 64 byte))
    (safe : AccessAllowed source access) : AccessAllowed target access := by
  obtain ⟨nowrap,region,member,regionNoWrap,lower,upper,permission⟩ := safe
  refine ⟨nowrap,region,by rw [←regions]; exact member,regionNoWrap,lower,upper,?_⟩
  cases load : access.load with
  | false => simpa only [load,Bool.false_eq_true,ite_false] using permission
  | true =>
    simp only [load,ite_true] at permission ⊢
    intro byte bound
    rw [←initialized load byte bound]
    exact permission byte bound

theorem replay_load_access (a : EntryInput) (bits : Nat) (source target : FragmentV1Machine.State)
    (related : ReplayMemory a bits source target) (address : Addr) (width : Nat)
    (inside : ∀ byte, byte < width → ReplayRetained a (address+BitVec.ofNat 64 byte))
    (regions : source.entry.regions = target.entry.regions)
    (safe : AccessAllowed source ⟨true,address,width⟩) : AccessAllowed target ⟨true,address,width⟩ := by
  apply replay_access_transfer source target ⟨true,address,width⟩ regions _ safe
  intro _ byte bound
  exact (related.retained _ (inside byte bound)).2

#print axioms replay_shaped_read_domain
#print axioms replay_load_access
end SDscan.Split.InlineIdent
