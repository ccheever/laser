import SDscan.Split.Line.RootSound

/-! [inferred] Positive root assignments are facts about the pinned ISA
semantics, independent of the remaining home-frame obligation.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — justify tracked assignments by actual loads, stores and scalar operations.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem root_ref_bound (r : Reg) : rootRegisterRef r ≤ 33 := by
  unfold rootRegisterRef
  split <;> omega

theorem root_register_value (a : EntryInput) (state : Arm64.State) (r : Reg) :
    rootSourceValue a state (rootRegisterRef r) = state.readX r := by
  by_cases valid : r.toNat < 31
  · have different : r.toNat ≠ 33 := by omega
    simp only [rootSourceValue,rootRegisterRef,rootValue,valid,different,↓reduceIte,
      ↓reduceDIte,Arm64.State.readX]
  · simp only [rootSourceValue,rootRegisterRef,valid,↓reduceIte,Arm64.State.readX,
      Bool.false_eq_true,↓reduceDIte]

theorem root_home_store (a : EntryInput) (state : Arm64.State) (rt : Reg) (off : Addr)
    (base : state.x 6 = a.frames) :
    (Arm64.exec (.memory false .x rt 6 (.offset off)) state).mem.readLE (a.frames+off) 8 =
      state.readX rt := by
  have baseX : state.readX 6 true = a.frames := by simpa +decide [Arm64.State.readX] using base
  change (state.mem.writeLE (state.readX 6 true+off) 8
    (((state.readX rt).setWidth 128).setWidth 64)).readLE (a.frames+off) 8 = state.readX rt
  rw [baseX]
  simpa using readLE_writeLE state.mem (a.frames+off) 8 (state.readX rt) (by decide)

theorem root_home_load (a : EntryInput) (state : Arm64.State) (rt : Reg) (off : Addr)
    (base : state.x 6 = a.frames) (valid : rt.toNat < 31) :
    rootValue a (Arm64.exec (.memory true .x rt 6 (.offset off)) state) rt.toNat =
      state.mem.readLE (a.frames+off) 8 := by
  have baseX : state.readX 6 true = a.frames := by simpa +decide [Arm64.State.readX] using base
  change rootValue a (state.writeX rt ((state.mem.readLE (state.readX 6 true+off) 8).setWidth 64)) rt.toNat = _
  rw [baseX]
  simp only [rootValue,valid,↓reduceDIte,Arm64.State.writeX,↓reduceIte,BitVec.setWidth_eq]

theorem root_copy_value (a : EntryInput) (state : Arm64.State) (rd rn : Reg)
    (valid : rd.toNat < 31) :
    rootValue a (Arm64.exec (.logical .x64 .orr false rd 31 (.shifted rn .lsl 0)) state) rd.toNat =
      state.readX rn := by
  change rootValue a (execLogical state .x64 .orr false rd 31 (.shifted rn .lsl 0)) rd.toNat = _
  simp +decide [execLogical,Arm64.operand,Arm64.State.read,Arm64.State.write,Arm64.State.readX,
    Arm64.State.writeX,rootValue,valid,Arm64.shift,Arm64.Width.bits]

theorem root_move_zero (a : EntryInput) (state : Arm64.State) (width : Arm64.Width) (rd : Reg)
    (amount : Nat) (valid : rd.toNat < 31) :
    rootValue a (Arm64.exec (.moveWide width .movz rd 0 amount) state) rd.toNat = 0 := by
  change rootValue a (execMoveWide state width .movz rd 0 amount) rd.toNat = _
  cases width <;> simp [execMoveWide,Arm64.State.write,Arm64.State.writeX,rootValue,valid,Arm64.Width.bits]

#print axioms root_home_store
#print axioms root_copy_value
end SDscan.Split.Line
