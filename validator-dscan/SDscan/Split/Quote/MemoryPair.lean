import SDscan.Split.Quote.MemoryLive

/-! [inferred] Paired memory instructions preserve bytes and initialized
ghosts and transfer the actual scalar/vector access permission. Read scope
concerns only the source execution and is distinct from read permission.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — couple byte effects, ghosts and access safety.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem exec_ghosts (instruction : Instr) (s t : FragmentV1Machine.State)
    (ghosts : s.initialized = t.initialized)
    (stores : Arm64.Conformance.stores instruction s.machine = Arm64.Conformance.stores instruction t.machine) :
    (Word.exec instruction s).initialized = (Word.exec instruction t).initialized := by
  funext address
  simp only [Word.exec,FragmentV1Machine.written,ghosts,stores]

theorem safe_transfer (instruction : Instr) (s t : FragmentV1Machine.State)
    (regions : s.entry.regions = t.entry.regions) (ghosts : s.initialized = t.initialized)
    (events : Lower.accesses instruction s.machine = Lower.accesses instruction t.machine)
    (safe : Word.Safe [instruction] s) : Word.Safe [instruction] t := by
  refine ⟨?_,trivial⟩
  intro event member
  apply (allowed_congr s t regions ghosts event).mp
  exact safe.1 event (events ▸ member)

theorem memory_store_value (before : Nat) (s t : Arm64.State) (same : RegisterAgree before s t)
    (size : Size) (rt rn : Reg) (mode : Address)
    (inputs : LiveBits.Included (Dead.effects (.memory false size rt rn mode)).1 before) :
    (if size == .q then s.readV rt else (s.readX rt).setWidth 128) =
      (if size == .q then t.readV rt else (t.readX rt).setWidth 128) := by
  have valueInputs := LiveBits.included_right _ _ _ inputs
  by_cases q : size = .q
  · have equal := LiveBits.vec_input before s t same.registers rt (by simpa [Dead.effects,q] using valueInputs)
    simpa only [q,Lower.size_beq,decide_true,ite_true] using equal
  · have equal := LiveBits.gp_input before s t same.registers rt (by simpa [Dead.effects,q] using valueInputs)
    simp only [Lower.size_beq,q,decide_false,Bool.false_eq_true,ite_false,equal]

theorem memory_common (a : EntryInput) (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (valid : offsetMode mode = true) (before : Nat) (s t : Arm64.State)
    (same : RegisterAgree before s t) (heap : CommonMemory a s.mem t.mem)
    (inputs : LiveBits.Included (Dead.effects (.memory load size rt rn mode)).1 before) :
    CommonMemory a (Arm64.exec (.memory load size rt rn mode) s).mem
      (Arm64.exec (.memory load size rt rn mode) t).mem := by
  cases load with
  | true =>
    rw [readOnly_memory _ rfl,readOnly_memory _ rfl]
    exact heap
  | false =>
    have addresses := memory_address_live before s t same false size rt rn mode inputs
    have values := memory_store_value before s t same size rt rn mode inputs
    rw [exec_memory_offset false size rt rn mode valid s,exec_memory_offset false size rt rn mode valid t]
    change CommonMemory a (s.mem.writeLE (Arm64.address s rn mode).1 size.bytes
      ((if size == .q then s.readV rt else (s.readX rt).setWidth 128).setWidth (8*size.bytes)))
      (t.mem.writeLE (Arm64.address t rn mode).1 size.bytes
      ((if size == .q then t.readV rt else (t.readX rt).setWidth 128).setWidth (8*size.bytes)))
    rw [addresses,values]
    exact common_store a s.mem t.mem heap _ _ _

structure MemoryPairResult (a : EntryInput) (mask : Nat) (instruction : Instr)
    (s t : FragmentV1Machine.State) : Prop where
  registers : RegisterAgree mask (Word.exec instruction s).machine (Word.exec instruction t).machine
  memory : CommonMemory a (Word.exec instruction s).machine.mem (Word.exec instruction t).machine.mem
  ghosts : (Word.exec instruction s).initialized = (Word.exec instruction t).initialized
  safe : Word.Safe [instruction] t

theorem memory_pair (a : EntryInput) (i j : Nat) (bound : i < 4359) (next : j ∈ Dead.next i)
    (load : Bool) (size : Size) (rt rn : Reg) (mode : Address) (valid : offsetMode mode = true)
    (actual : Dead.code i = .memory load size rt rn mode)
    (s t : FragmentV1Machine.State) (same : RegisterAgree (Dead.live i) s.machine t.machine)
    (heap : CommonMemory a s.machine.mem t.machine.mem) (ghosts : s.initialized = t.initialized)
    (regions : s.entry.regions = t.entry.regions) (safe : Word.Safe [Dead.code i] s)
    (scope : ∀ event ∈ Lower.accesses (Dead.code i) s.machine, event.load = true →
      ∀ byte, byte < event.bytes → commonByte a (event.addr+BitVec.ofNat 64 byte)) :
    MemoryPairResult a (Dead.live j) (Dead.code i) s t := by
  have inputs := live_inputs i bound
  have carry := fun bit hi wanted absent => live_carried i j bound next bit hi wanted absent
  rw [actual] at inputs carry safe scope ⊢
  have addresses := memory_address_live (Dead.live i) s.machine t.machine same load size rt rn mode inputs
  have events := memory_events_equal load size rt rn mode s.machine t.machine addresses
  refine ⟨memory_live load size rt rn mode valid _ _ s.machine t.machine same inputs carry ?_,
    memory_common a load size rt rn mode valid _ s.machine t.machine same heap inputs,
    exec_ghosts _ s t ghosts events.2,safe_transfer _ s t regions ghosts events.1 safe⟩
  intro isLoad
  subst load
  have bytes : s.machine.mem.readLE (Arm64.address s.machine rn mode).1 size.bytes =
      t.machine.mem.readLE (Arm64.address s.machine rn mode).1 size.bytes := by
    apply common_read a _ _ heap
    exact scope ⟨true,(Arm64.address s.machine rn mode).1,size.bytes⟩ (by simp [Lower.accesses]) rfl
  simpa only [addresses] using bytes

#print axioms memory_pair
end SDscan.Split.Quote
