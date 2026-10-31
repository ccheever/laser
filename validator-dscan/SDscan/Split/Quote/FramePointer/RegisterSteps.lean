import SDscan.Split.Quote.FramePointer.Access

/-! [inferred] Interpret the actual MOVZ/ADD pointer setup and x16 reloads.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive pointer values from the checked real instruction predecessors.
-/
namespace SDscan.Split.Quote.FramePointer
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem movz_value (state : Arm64.State) (target : Nat) (bound : target < 65536) :
    (Arm64.exec (.moveWide .x64 .movz 0 (BitVec.ofNat 16 target) 0) state).x 0 = BitVec.ofNat 64 target := by
  have widened : (BitVec.ofNat 16 target).setWidth 64 = BitVec.ofNat 64 target :=
    BitVec.setWidth_ofNat_of_le_of_lt (by decide) bound
  simpa [Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits] using widened

theorem setup_step (run : Run 2) (state : FragmentV1Machine.State) (i : Nat)
    (reached : SourceReachable run state) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (before : Context run state) :
    SetupKnown run (Word.exec (Dead.code i) state) := by
  intro j jb afterPC tag wanted
  have edge := actual_edge run state i j reached bound jb pc afterPC before.links.link
  have check := ((point_checked i bound).1 j edge).1
  rw [setupEdge,wanted] at check
  obtain ⟨frame,target⟩ := tag
  cases frame with
  | false =>
    have actual : target < 65536 ∧ Dead.code i = .moveWide .x64 .movz 0 (BitVec.ofNat 16 target) 0 := of_decide_eq_true check
    rw [actual.2]
    exact movz_value state.machine target actual.1
  | true =>
    have checks := Bool.and_eq_true_iff.mp check
    have actual : Dead.code i = .addSub .x64 false false 0 6 (.shifted 0 .lsl 0) := of_decide_eq_true checks.1
    have sourceTag : setup i = some (false,target) := beq_iff_eq.mp checks.2
    have old := before.setup i bound pc (false,target) sourceTag
    change state.machine.x 0 = BitVec.ofNat 64 target at old
    rw [actual]
    change (Arm64.execAdd state.machine .x64 false false 0 6 (.shifted 0 .lsl 0)).x 0 = run.a.frames+BitVec.ofNat 64 target
    simp [SShape.Split.Memory.Classifiers.exec_add,SShape.Split.Memory.Classifiers.stackOperand,Arm64.State.readX,Arm64.State.writeX,
      Arm64.State.write,Arm64.operand,Arm64.shift,Arm64.State.read,Arm64.Width.bits,old,reached.frame run state]

theorem reg16_step (run : Run 2) (state : FragmentV1Machine.State) (i : Nat)
    (reached : SourceReachable run state) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (safe : Word.Safe [Dead.code i] state)
    (before : Context run state) : Reg16Known run (Word.exec (Dead.code i) state) := by
  intro j jb afterPC target wanted
  have edge := actual_edge run state i j reached bound jb pc afterPC before.links.link
  have check := ((point_checked i bound).1 j edge).2
  rw [reg16Edge,wanted] at check
  rcases Bool.or_eq_true_iff.mp check with loaded | carried
  · obtain ⟨h,member,actual,targetEq⟩ := load16_form (Dead.code i) target loaded
    rw [actual] at safe ⊢
    have permission := safe.1 ⟨true,state.machine.x 6+BitVec.ofNat 64 h.offset,8⟩ (by simp [Lower.accesses,Arm64.address,Arm64.State.readX,Arm64.Size.bytes])
    obtain ⟨_nowrap,_region,_found,_regionNoWrap,_start,_end,initialized⟩ := permission
    have first : state.initialized (state.machine.x 6+BitVec.ofNat 64 h.offset) = true := by
      simpa only [BitVec.add_zero] using initialized 0 (by change (0 : Nat) < 8; decide)
    have frame := reached.frame run state
    rw [frame] at first
    have word := before.homes h member first
    have loaded := SShape.Split.Control.load_register state.machine .x (16 : Fin 31) (6 : Fin 31) (.offset (BitVec.ofNat 64 h.offset))
      trivial (by decide) (16 : Fin 31)
    change (Arm64.exec (.memory true .x 16 6 (.offset (BitVec.ofNat 64 h.offset))) state.machine).x 16 = _
    simpa [Arm64.address,Recipe.read_reg,Arm64.State.readX,Arm64.Size.bytes,frame,word,targetEq,BitVec.setWidth_eq,
      show Recipe.reg (16 : Fin 31) = (16 : Reg) from rfl,show Recipe.reg (6 : Fin 31) = (6 : Reg) from rfl] using loaded
  · have kept := Bool.and_eq_true_iff.mp carried
    have sourceTag : frame16 i = some target := beq_iff_eq.mp kept.2
    change (Arm64.exec (Dead.code i) state.machine).x 16 = _
    rw [preserves16_sound _ kept.1 state.machine]
    exact before.reg16 i bound pc target sourceTag

end SDscan.Split.Quote.FramePointer
