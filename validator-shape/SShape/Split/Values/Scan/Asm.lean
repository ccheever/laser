import SShape.Split.Values.Scan.Code

-- @ref LLP 0002.003#34-producers — expose scan loads and cursor updates as single-step field equations.
namespace SShape.Split.Values.Scan
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Asm ProjectionAsm
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

@[simp] theorem load_x (state : Arm64.State) (size : Arm64.Size) (rt rn : Reg) (mode : Address) (q : Fin 31)
    (scalar : size ≠ .q) (plain : STune.Split.Values.plain mode) :
    (Arm64.exec (.memory true size rt rn mode) state).x q =
      if q.val = rt.toNat then STune.Split.Values.loadValue state size rn mode else state.x q := by
  rw [STune.Split.Values.load_state state size rt rn mode scalar plain]
  exact write_x state rt _ false q

@[simp] theorem load_flags (state : Arm64.State) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (scalar : size ≠ .q) (plain : STune.Split.Values.plain mode) :
    (Arm64.exec (.memory true size rt rn mode) state).flags = state.flags := by
  rw [STune.Split.Values.load_state state size rt rn mode scalar plain]
  unfold State.writeX
  split <;> rfl

@[simp] theorem offset_plain (offset : Addr) : STune.Split.Values.plain (.offset offset) := ⟨offset,Or.inl rfl⟩
@[simp] theorem reg_plain (r : Reg) (ext : Extend) (amount : Nat) : STune.Split.Values.plain (.reg r ext amount) := ⟨0,Or.inr ⟨r,ext,amount,rfl⟩⟩

@[simp] theorem add_x (state : Arm64.State) (rd rn : Reg) (imm : Addr) (q : Fin 31) :
    (Arm64.exec (.addSub .x64 false false rd rn (.imm imm)) state).x q =
      if q.val = rd.toNat then state.readX rn true+imm else state.x q := by
  rw [add_imm_r]
  exact write_x state rd _ true q
@[simp] theorem add_flags (state : Arm64.State) (rd rn : Reg) (imm : Addr) :
    (Arm64.exec (.addSub .x64 false false rd rn (.imm imm)) state).flags = state.flags := by
  rw [add_imm_r]
  unfold State.writeX
  split <;> first | rfl | (split <;> rfl)

@[simp] theorem eor_x (state : Arm64.State) (rd rn rm : Reg) (q : Fin 31) :
    (Arm64.exec (.logical .x64 .eor false rd rn (.shifted rm .lsl 0)) state).x q =
      if q.val = rd.toNat then state.readX rn ^^^ state.readX rm else state.x q := by
  have equation : Arm64.exec (.logical .x64 .eor false rd rn (.shifted rm .lsl 0)) state =
      {state.writeX rd (state.readX rn ^^^ state.readX rm) with pc := state.pc+4} := by
    simp [Arm64.execLogical,State.read,State.write,Arm64.Width.bits,Arm64.operand,Arm64.shift]
  rw [equation]
  exact write_x state rd _ false q
@[simp] theorem eor_flags (state : Arm64.State) (rd rn rm : Reg) :
    (Arm64.exec (.logical .x64 .eor false rd rn (.shifted rm .lsl 0)) state).flags = state.flags := by
  simp [Arm64.execLogical,State.read,State.write,State.writeX,Arm64.Width.bits]
  split <;> rfl

end SShape.Split.Values.Scan

namespace SShape.Split.Values.Scan
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Asm ProjectionAsm
@[simp] theorem frame_load_x (state : Arm64.State) (q : Fin 31) :
    (Arm64.exec (.memory true .x (1#5) (6#5) (.offset (19616#64))) state).x q =
      if q.val = 1 then descriptor state else state.x q := by
  rw [load_x state .x (1#5) (6#5) (.offset (19616#64)) q (by decide) (offset_plain _)]
  rfl
@[simp] theorem byte_load_x (state : Arm64.State) (rt : Reg) (q : Fin 31) :
    (Arm64.exec (.memory true .b rt (1#5) (.reg (13#5) .uxtx 0)) state).x q =
      if q.val = rt.toNat then (state.mem.readLE (state.x 1+state.x 13) 1).setWidth 64 else state.x q := by
  rw [load_x state .b rt (1#5) (.reg (13#5) .uxtx 0) q (by decide) (reg_plain _ _ _)]
  simp [STune.Split.Values.loadValue,Arm64.address,State.readX,Arm64.extend,Arm64.shift,Arm64.Size.bytes]
@[simp] theorem frame_load_flags (state : Arm64.State) :
    (Arm64.exec (.memory true .x (1#5) (6#5) (.offset (19616#64))) state).flags = state.flags :=
  load_flags _ _ _ _ _ (by decide) (offset_plain _)
@[simp] theorem byte_load_flags (state : Arm64.State) (rt : Reg) :
    (Arm64.exec (.memory true .b rt (1#5) (.reg (13#5) .uxtx 0)) state).flags = state.flags :=
  load_flags _ _ _ _ _ (by decide) (reg_plain _ _ _)
end SShape.Split.Values.Scan
