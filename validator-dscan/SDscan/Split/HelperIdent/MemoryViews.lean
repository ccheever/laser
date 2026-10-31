import SDscan.Split.HelperIdent.MemoryRead

/-! [inferred] Scalar loads write only their actual destination register;
private home names are handled by the separate memory relation.
-- @ref LLP 0002.003#34-producers — project actual unchanged memory instructions to live scalar values.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem memory_load_view (frame : Addr) (s : Arm64.State) (size : Size) (rt rn : Reg) (mode : Address)
    (scalar : size ≠ .q) (rtBound : rt.toNat < 31)
    (noWB : SClean.RegisterPath.noWriteback (.memory true size rt rn mode) = true) (q : Nat) :
    SPromote.WordView.view 3238 frame (Arm64.exec (.memory true size rt rn mode) s) q =
      if q = rt.toNat then (s.mem.readLE (Arm64.address s rn mode).1 size.bytes).setWidth 64 else SPromote.WordView.view 3238 frame s q := by
  let dest : Fin 31 := ⟨rt.toNat,rtBound⟩
  have regEq : rt = Recipe.reg dest := by
    apply BitVec.eq_of_toNat_eq
    rw [Recipe.reg_toNat]
  rw [memory_load_state s size rt rn mode scalar noWB,SPromote.WordView.pc]
  rw [regEq,SPromote.WordView.write_register]
  simp only [SPromote.Placement.write,Recipe.reg_toNat]

theorem memory_load_definitions (index : Nat) (notGate : gate index = false) (notAt : atCall index = false)
    (size : Size) (rt rn : Reg) (mode : Address) (rtBound : rt.toNat < 31)
    (instruction : Typing.instruction index = .memory true size rt rn mode) : definitions index = [rt.toNat] := by
  simp only [definitions,notGate,notAt,Bool.false_eq_true,↓reduceIte,instruction]
  simp [SPromote.Static.effects,SPromote.Static.normalize,SPromote.Static.destination,SPromote.Static.register,
    SPromote.Static.ordered,SPromote.Static.insert,rtBound,show rt.toNat < 34 by omega]

theorem load_home_definitions (index : Nat) (notGate : gate index = false) (notAt : atCall index = false)
    (size : Size) (rt rn : Reg) (mode : Address) (instruction : Typing.instruction index = .memory true size rt rn mode) :
    homeDefinitions index = [] := by
  simp only [homeDefinitions,notGate,notAt,Bool.false_eq_true,↓reduceIte,instruction]

theorem cell_pair_frame (a : EntryInput) (offset : Nat) (source target nextSource nextTarget : FragmentV1Machine.State)
    (old : CellPair a offset source target)
    (left : ∀ byte, byte < 8 → nextSource.machine.mem (a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) = source.machine.mem (a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) ∧
      nextSource.initialized (a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) = source.initialized (a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte))
    (right : ∀ byte, byte < 8 → nextTarget.machine.mem (a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) = target.machine.mem (a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) ∧
      nextTarget.initialized (a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) = target.initialized (a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte)) :
    CellPair a offset nextSource nextTarget := by
  refine ⟨?_,?_⟩
  · have l : nextSource.machine.mem.readLE (a.frames+BitVec.ofNat 64 offset) 8 = source.machine.mem.readLE (a.frames+BitVec.ofNat 64 offset) 8 :=
      Lower.readLE_congr _ _ _ _ (fun byte bound => (left byte bound).1)
    have r : nextTarget.machine.mem.readLE (a.frames+BitVec.ofNat 64 offset) 8 = target.machine.mem.readLE (a.frames+BitVec.ofNat 64 offset) 8 :=
      Lower.readLE_congr _ _ _ _ (fun byte bound => (right byte bound).1)
    exact l.trans (old.1.trans r.symm)
  · intro byte bound
    exact (left byte bound).2.trans ((old.2 byte bound).trans (right byte bound).2.symm)

#print axioms memory_load_view
end SDscan.Split.HelperIdent.Contextual
