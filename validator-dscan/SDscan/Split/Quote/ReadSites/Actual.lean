import SDscan.Split.Quote.ReadSites.Data

/-! [observed] Literal quote dispatch words and exact value/flag calculations.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain ordinary and escaped-byte guards.
-/
namespace SDscan.Split.Quote.ReadSites
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SShape.Split.Memory.Classifiers
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem code78 : Dead.code 78 = .memory true .x 1 6 (.offset 0x4ca0) := by decide +kernel
theorem code3671 : Dead.code 3671 = .memory true .x 1 6 (.offset 0x47c8) := by decide +kernel
theorem code3690 : Dead.code 3690 = .memory true .x 1 6 (.offset 0x47c8) := by decide +kernel
theorem code3669 : Dead.code 3669 = .addSub .x64 true true 31 11 (.shifted 9 .lsl 0) := by decide +kernel
theorem code3684 : Dead.code 3684 = .addSub .x64 true true 31 11 (.shifted 9 .lsl 0) := by decide +kernel
theorem code3670 : Dead.code 3670 = .branchCond 2 196 := by decide +kernel
theorem code3685 : Dead.code 3685 = .branchCond 1 20 := by decide +kernel
theorem code3674 : Dead.code 3674 = .addSub .x64 false false 0 11 (.imm 1) := by decide +kernel
theorem code3675 : Dead.code 3675 = .logical .x64 .orr false 11 31 (.shifted 0 .lsl 0) := by decide +kernel

theorem preserves11_sound (instruction : Instr) (checked : preserves11 instruction = true) (state : Arm64.State) :
    (Arm64.exec instruction state).x 11 = state.x 11 := by
  cases instruction
  all_goals first | rfl | (apply scalar_preserves_register; simpa only [preserves11] using checked) | skip
  case branch link off => cases link <;> rfl
  case vecToGP width bits rd rn index =>
    have different : rd ≠ 11 := by simpa [preserves11,beq_iff_eq] using checked
    change (state.write width rd _).x 11 = _
    apply SPromote.SummarySound.register_write_frame
    intro equal
    exact different (BitVec.eq_of_toNat_eq equal.symm)

theorem compare_flags (state : FragmentV1Machine.State) :
    (Word.exec (.addSub .x64 true true 31 11 (.shifted 9 .lsl 0)) state).machine.flags = quoteFlags (state.machine.x 11) (state.machine.x 9) := by
  change (Arm64.execAdd state.machine .x64 true true 31 11 (.shifted 9 .lsl 0)).flags = _
  simp [exec_sub,stackOperand,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
    Arm64.operand,Arm64.shift,Arm64.Width.bits]

theorem advance_value (state : FragmentV1Machine.State) :
    (Word.exec (Dead.code 3674) state).machine.x 0 = state.machine.x 11+1 := by
  rw [code3674]
  change (Arm64.execAdd state.machine .x64 false false 0 11 (.imm 1)).x 0 = _
  simp +instances [exec_add,stackOperand,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
    Arm64.operand,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl]

theorem cursor_value (state : FragmentV1Machine.State) :
    (Word.exec (Dead.code 3675) state).machine.x 11 = state.machine.x 0 := by
  rw [code3675]
  change (Arm64.execLogical state.machine .x64 .orr false 11 31 (.shifted 0 .lsl 0)).x 11 = _
  dsimp only [Arm64.execLogical,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
    Arm64.operand,Arm64.shift,Arm64.Width.bits]
  simp [show (11 : Fin 31).val = 11 from rfl]

theorem protected_stores (run : Run 2) (stores : MemoryPremises.Stores run) : ProtectedStoreInvariant run :=
  quote_store_protected run (FramePointer.source_quote_stores run (RootEnd.base_stores run (MemoryPremises.base_stores run stores)))

theorem source_load (run : Run 2) (stores : MemoryPremises.Stores run) (state : FragmentV1Machine.State)
    (reached : SourceReachable run state) (home : Nat) (member : home ∈ sourceHomes)
    (safe : Word.Safe [.memory true .x 1 6 (.offset (BitVec.ofNat 64 home))] state) :
    (Word.exec (.memory true .x 1 6 (.offset (BitVec.ofNat 64 home))) state).machine.x 1 = run.a.source := by
  have permission := safe.1 ⟨true,state.machine.x 6+BitVec.ofNat 64 home,8⟩ (by simp [Lower.accesses,Arm64.address,Arm64.State.readX,Arm64.Size.bytes])
  obtain ⟨_nowrap,_region,_found,_regionNoWrap,_start,_end,initialized⟩ := permission
  have first : state.initialized (state.machine.x 6+BitVec.ofNat 64 home) = true := by
    simpa only [BitVec.add_zero] using initialized 0 (by change (0 : Nat) < 8; decide)
  have frame := reached.frame run state
  rw [frame] at first
  have known := (source_home_state run (protected_stores run stores) state reached).homes home member first
  have loaded := SShape.Split.Control.load_register state.machine .x (1 : Fin 31) (6 : Fin 31) (.offset (BitVec.ofNat 64 home)) trivial (by decide) (1 : Fin 31)
  have value : (Word.exec (.memory true .x 1 6 (.offset (BitVec.ofNat 64 home))) state).machine.x 1 = state.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 home) 8 := by
    simpa [Word.exec,Arm64.address,Recipe.read_reg,Arm64.State.readX,Arm64.Size.bytes,frame,BitVec.setWidth_eq,
      show Recipe.reg (1 : Fin 31) = (1 : Reg) from rfl,show Recipe.reg (6 : Fin 31) = (6 : Reg) from rfl] using loaded
  exact value.trans known

end SDscan.Split.Quote.ReadSites
