import SShape.Split.Memory.MemoryOperands
import SShape.Split.Memory.DemandExtra

-- @ref LLP 0002.003#34-producers — private symbolic slot names are disjoint from all physical register and flag locations.
namespace SShape.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def slotNames (size : Size) (rn : Reg) (mode : Address) : List Nat :=
  match size,rn.toNat,mode with
  | .x,6,.offset off => if SPromote.Static.plan (100000+off.toNat) ≠ 100000+off.toNat then [100000+off.toNat] else []
  | _,_,_ => []

theorem slot_high (size : Size) (rn : Reg) (mode : Address) (q : Nat) (member : q ∈ slotNames size rn mode) : 100000 ≤ q := by
  unfold slotNames at member
  split at member
  · split at member
    · simp only [List.mem_singleton] at member
      omega
    · contradiction
  · contradiction

theorem memory_definitions (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (summary : SPromote.Static.Effects) (raw : SPromote.Static.effects (.memory load size rt rn mode) = some summary)
    (physical : rt.toNat < 31) (q : Nat) (small : q < 34) :
    q ∈ summary.definitions ↔ load = true ∧ q = rt.toNat := by
  simp only [SPromote.Static.effects,Bind.bind,Option.bind,Pure.pure,Option.some.injEq] at raw
  rw [←raw]
  simp only [SPromote.SummarySound.mem_normalize_definitions]
  cases load with
  | false =>
    change q ∈ slotNames size rn mode ↔ false = true ∧ q = rt.toNat
    simp only [Bool.false_eq_true,false_and,iff_false]
    intro member
    have high := slot_high size rn mode q member
    omega
  | true =>
    simp [SPromote.Static.destination,SPromote.Static.register,physical]

theorem load_state (state : Arm64.State) (size : Size) (rt rn : Reg) (mode : Address)
    (scalar : size ≠ .q) (modePlain : STune.Split.Memory.plain mode) :
    Arm64.exec (.memory true size rt rn mode) state =
      {state.writeX rt (STune.Split.Memory.loadValue state size rn mode) with pc := state.pc+4} := by
  have notVector : (size == .q) = false := by cases size <;> first | rfl | contradiction
  simp only [Lower.exec_memory,Arm64.execMemory,notVector,Bool.false_eq_true,↓reduceIte,
    STune.Split.Memory.address_plain state rn mode modePlain,Arm64.writeback,
    STune.Split.Memory.loadValue]

theorem write_flags (state : Arm64.State) (rt : Reg) (value : Addr) :
    (state.writeX rt value).flags = state.flags := by
  unfold Arm64.State.writeX
  split <;> rfl

theorem memory_after (i : Nat) (bound : i < 4419) (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (source target : Arm64.State) (shared : Shared i source target)
    (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (shape : Certificate.source i = .memory load size rt rn mode) (notLink : rt.toNat ≠ 30)
    (equalRead : load = true → STune.Split.Memory.loadValue source size rn mode = STune.Split.Memory.loadValue target size rn mode) :
    After i (Arm64.exec (.memory load size rt rn mode) source) (Arm64.exec (.memory load size rt rn mode) target) := by
  have form := (Demand.ordinary i bound outside normal).1
  rw [shape] at form
  have form := memory_target_form load size rt rn mode form notLink
  obtain ⟨scalar,physical,_,_,_,plain,_⟩ := STune.Split.Memory.MetadataSound.target_memory load size rt rn mode form
  obtain ⟨summary,raw,uses,defs⟩ := memory_raw i bound outside normal load size rt rn mode shape
  have noWriteback : SPromote.SummarySound.NoWriteback (.memory load size rt rn mode) := by
    cases mode <;> first | trivial | contradiction
  constructor
  · intro q member
    have notLinkQ : q.val ≠ 30 := by
      intro same
      rcases List.mem_append.mp member with live | defined
      · have data := Demand.live_data i bound q.val live
        rcases data with physical | flag <;> omega
      · exact Demand.definitions_no_link i bound (by simpa only [same] using defined)
    by_cases written : q.val ∈ summary.definitions
    · obtain ⟨rfl,hit⟩ := (memory_definitions load size rt rn mode summary raw physical q.val (by have := q.isLt; omega)).mp written
      rw [load_state source size rt rn mode scalar plain,load_state target size rt rn mode scalar plain]
      simp only [Arm64.State.writeX,physical,↓reduceDIte]
      simpa only [hit,↓reduceIte] using equalRead rfl
    · rw [SPromote.SummarySound.register_frame _ summary raw noWriteback source q written,
        SPromote.SummarySound.register_frame _ summary raw noWriteback target q written]
      apply shared.1 q
      rcases List.mem_append.mp member with live | defined
      · exact live
      · exact False.elim (written ((defs q.val (by have := q.isLt; omega) notLinkQ).mp defined))
  · intro member
    have untouched : 32 ∉ summary.definitions := by
      intro written
      have hit := (memory_definitions load size rt rn mode summary raw physical 32 (by decide)).mp written
      omega
    have flags (state : Arm64.State) : (Arm64.exec (.memory load size rt rn mode) state).flags = state.flags := by
      cases load with
      | false => rw [STune.Split.Memory.store_state state size rt rn mode scalar plain]
      | true => rw [load_state state size rt rn mode scalar plain]; exact write_flags state rt _
    rw [flags source,flags target]
    apply shared.2
    rcases List.mem_append.mp member with live | defined
    · exact live
    · exact False.elim (untouched ((defs 32 (by decide) (by decide)).mp defined))

end SShape.Split.Memory
