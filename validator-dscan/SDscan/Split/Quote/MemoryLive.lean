import SDscan.Split.Quote.VectorLive
import SDscan.Split.Quote.HeapMemory

/-! [inferred] Unchanged offset and register-indexed loads/stores preserve
the semantic demand relation. Read-value equality is an explicit memory
obligation; it is never inferred from access permission alone.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — interpret actual memory operations on paired states.
-/
namespace SDscan.Split.Quote
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def offsetMode : Address → Bool
  | .offset _ | .reg .. => true
  | _ => false

theorem gp_input_sp (mask : Nat) (s t : State) (same : RegisterAgree mask s t)
    (r : Reg) (sp : Bool) (inputs : LiveBits.Included (Dead.gp r) mask) :
    s.readX r sp = t.readX r sp := by
  have ordinary := LiveBits.gp_input mask s t same.registers r inputs
  by_cases valid : r.toNat < 31
  · simpa only [State.readX,valid,↓reduceDIte] using ordinary
  · cases sp <;> simp [State.readX,valid,same.stack]

theorem address_live (mask : Nat) (s t : State) (same : RegisterAgree mask s t)
    (base : Reg) (mode : Address)
    (baseInputs : LiveBits.Included (Dead.gp base) mask)
    (indexInputs : LiveBits.Included (Dead.address mode) mask) :
    Arm64.address s base mode = Arm64.address t base mode := by
  have common := gp_input_sp mask s t same base true baseInputs
  cases mode with
  | offset off => simp only [Arm64.address,common]
  | reg r extend amount =>
    have index := LiveBits.gp_input mask s t same.registers r indexInputs
    simp only [Arm64.address,common,index]
  | pre off => simp only [Arm64.address,common]
  | post off => simp only [Arm64.address,common]

def memoryResult (load : Bool) (size : Size) (rt rn : Reg) (mode : Address) (s : State) : State :=
  if load then
    if size == .q then s.writeV rt ((s.mem.readLE (Arm64.address s rn mode).1 16).setWidth 128)
    else s.writeX rt ((s.mem.readLE (Arm64.address s rn mode).1 size.bytes).setWidth 64)
  else
    let value := if size == .q then s.readV rt else (s.readX rt).setWidth 128
    {s with mem := s.mem.writeLE (Arm64.address s rn mode).1 size.bytes (value.setWidth (8*size.bytes))}

theorem exec_memory_offset (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (valid : offsetMode mode = true) (s : State) :
    Arm64.exec (.memory load size rt rn mode) s = {memoryResult load size rt rn mode s with pc := s.pc+4} := by
  cases mode <;> first | rfl | contradiction

theorem memory_address_live (before : Nat) (s t : State) (same : RegisterAgree before s t)
    (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (inputs : LiveBits.Included (Dead.effects (.memory load size rt rn mode)).1 before) :
    Arm64.address s rn mode = Arm64.address t rn mode := by
  apply address_live before s t same rn mode
  · exact LiveBits.included_left _ _ _ (LiveBits.included_left _ _ _ inputs)
  · exact LiveBits.included_right _ _ _ (LiveBits.included_left _ _ _ inputs)

theorem memory_live (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (valid : offsetMode mode = true) (before after : Nat) (s t : State) (same : RegisterAgree before s t)
    (inputs : LiveBits.Included (Dead.effects (.memory load size rt rn mode)).1 before)
    (carry : ∀ bit, bit < 7 → after.testBit bit = true →
      (Dead.effects (.memory load size rt rn mode)).2.testBit bit = false → before.testBit bit = true)
    (read : load = true → s.mem.readLE (Arm64.address s rn mode).1 size.bytes =
      t.mem.readLE (Arm64.address t rn mode).1 size.bytes) :
    RegisterAgree after (Arm64.exec (.memory load size rt rn mode) s)
      (Arm64.exec (.memory load size rt rn mode) t) := by
  rw [exec_memory_offset load size rt rn mode valid s,exec_memory_offset load size rt rn mode valid t]
  have noWriteback : Dead.writeback rn mode = 0 := by cases mode <;> simp_all [offsetMode,Dead.writeback]
  have result : RegisterAgree after (memoryResult load size rt rn mode s) (memoryResult load size rt rn mode t) := by
    cases load with
    | false =>
      have prior := same.weaken (by
        intro bit hi wanted
        apply carry bit hi wanted
        simp [Dead.effects,noWriteback])
      exact prior.reheap _ _
    | true =>
      have values := read rfl
      by_cases q : size = .q
      · subst size
        apply same.writeV rt _ _ (by simpa only [Size.bytes,BitVec.setWidth_eq] using values)
        simpa [Dead.effects,noWriteback] using carry
      · have output := same.writeX rt
          ((s.mem.readLE (Arm64.address s rn mode).1 size.bytes).setWidth 64)
          ((t.mem.readLE (Arm64.address t rn mode).1 size.bytes).setWidth 64)
          (congrArg (BitVec.setWidth 64) values) (by simpa [Dead.effects,noWriteback,q] using carry)
        simpa [memoryResult,q] using output
  exact result.withPC (s.pc+4) (t.pc+4) (congrArg (·+4) same.pc)

theorem memory_events_equal (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (s t : State) (addresses : Arm64.address s rn mode = Arm64.address t rn mode) :
    Lower.accesses (.memory load size rt rn mode) s = Lower.accesses (.memory load size rt rn mode) t ∧
    Arm64.Conformance.stores (.memory load size rt rn mode) s = Arm64.Conformance.stores (.memory load size rt rn mode) t := by
  cases load <;> simp [Lower.accesses,Arm64.Conformance.stores,addresses]

#print axioms memory_live
end SDscan.Split.Quote
