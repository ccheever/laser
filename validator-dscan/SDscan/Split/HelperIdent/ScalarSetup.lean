import SDscan.Split.HelperIdent.SavesFields
import SDscan.Split.HelperIdent.ScalarGuards

/-! [inferred] The scalar hyphen arm saves its cursor/limit and prepares the
actual overlapping-byte lookahead argument in disjoint frame homes.
-- @ref LLP 0002.003#34-producers — retain all descriptor and saved-cursor origins through the scalar call.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SShape.Split.Values.Asm SShape.Split.Values.ProjectionAsm SShape.Split.Values.Scan
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

def scalarArg : List Instr := [one_target_instruction% 1863,one_target_instruction% 1864]
def scalarSetup : List Instr := sourceSlice 26 11

theorem scalar_setup_split : scalarSetup = sourceSlice 26 9++scalarArg := by decide +kernel

 theorem scalar_arg_fields (s : Arm64.State) :
    (Lower.execList scalarArg s).x 6 = s.x 6 ∧
    (Lower.execList scalarArg s).x 11 = s.x 11 ∧
    (Lower.execList scalarArg s).x 10 = s.x 10 ∧
    (Lower.execList scalarArg s).mem = s.mem.writeLE (s.x 6+2224) 8 (s.x 11+1) := by
  simp only [scalarArg,Lower.execList_cons,Lower.execList_nil,add_imm_r,store_x,State.readX,State.writeX,
    BitVec.reduceToNat,Fin.val_ofNat,Nat.reduceLT,↓reduceDIte,↓reduceIte]
  simp only [show (6 : Fin 31).val = 6 from rfl,show (11 : Fin 31).val = 11 from rfl,show (10 : Fin 31).val = 10 from rfl,show (6 : Nat) ≠ 0 by decide,show (11 : Nat) ≠ 0 by decide,show (10 : Nat) ≠ 0 by decide,↓reduceIte]
  simp only [Fin.instOfNat,Fin.ofNat,Nat.reduceMod,BitVec.ofNat_eq_ofNat]
  exact ⟨trivial,trivial,trivial,rfl⟩

 theorem scalar_setup_aux (s saved after : Arm64.State)
    (nowrap : (s.x 6).toNat+25904 ≤ 2^64)
    (saves : saved.x 6 = s.x 6 ∧ saved.x 11 = s.x 11 ∧ saved.x 10 = s.x 10 ∧
      saved.mem.readLE (s.x 6+(2272#64)) 8 = s.mem.readLE (s.x 6+(8424#64)) 8 ∧
      saved.mem.readLE (s.x 6+(2280#64)) 8 = s.mem.readLE (s.x 6+(8432#64)) 8 ∧
      saved.mem.readLE (s.x 6+(8400#64)) 8 = s.x 11 ∧ saved.mem.readLE (s.x 6+(8392#64)) 8 = s.x 10)
    (argument : after.x 6 = saved.x 6 ∧ after.x 11 = saved.x 11 ∧ after.x 10 = saved.x 10 ∧
      after.mem = saved.mem.writeLE (saved.x 6+(2224#64)) 8 (saved.x 11+(1#64))) :
    after.x 6 = s.x 6 ∧ after.x 11 = s.x 11 ∧ after.x 10 = s.x 10 ∧
    atIndex after = s.x 11+(1#64) ∧
    atSource after = s.mem.readLE (s.x 6+(8424#64)) 8 ∧
    atCapacity after = s.mem.readLE (s.x 6+(8432#64)) 8 ∧
    after.mem.readLE (s.x 6+(8400#64)) 8 = s.x 11 ∧
    after.mem.readLE (s.x 6+(8392#64)) 8 = s.x 10 := by
  have frame : saved.x 6 = s.x 6 := saves.1
  have savedWrap : (saved.x 6).toNat+25904 ≤ 2^64 := by rw [frame]; exact nowrap
  have readOther (offset : Nat) (aligned : offset%8 = 0) (bound : offset+8 ≤ 25904) (different : (2224 : Nat) ≠ offset) :
      after.mem.readLE (s.x 6+BitVec.ofNat 64 offset) 8 = saved.mem.readLE (s.x 6+BitVec.ofNat 64 offset) 8 := by
    rw [argument.2.2.2,←frame]
    have read := frame_read_store_at (saved.x 6) saved.mem savedWrap 2224 offset (by decide) aligned (by decide) bound (saved.x 11+(1#64))
    rw [if_neg different] at read
    exact read
  refine ⟨argument.1.trans frame,argument.2.1.trans saves.2.1,argument.2.2.1.trans saves.2.2.1,?_,?_,?_,?_,?_⟩
  · change after.mem.readLE (after.x 6+(2224#64)) 8 = _
    rw [argument.1,argument.2.2.2]
    exact (readLE_writeLE _ _ 8 _ (by decide)).trans (congrArg (fun x : Addr => x+(1#64)) saves.2.1)
  · change after.mem.readLE (after.x 6+(2272#64)) 8 = _
    rw [argument.1,frame]
    exact (readOther 2272 (by decide) (by decide) (by decide)).trans saves.2.2.2.1
  · change after.mem.readLE (after.x 6+(2280#64)) 8 = _
    rw [argument.1,frame]
    exact (readOther 2280 (by decide) (by decide) (by decide)).trans saves.2.2.2.2.1
  · exact (readOther 8400 (by decide) (by decide) (by decide)).trans saves.2.2.2.2.2.1
  · exact (readOther 8392 (by decide) (by decide) (by decide)).trans saves.2.2.2.2.2.2

 theorem scalar_setup_fields (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64) :
    (Lower.execList scalarSetup s).x 6 = s.x 6 ∧
    (Lower.execList scalarSetup s).x 11 = s.x 11 ∧
    (Lower.execList scalarSetup s).x 10 = s.x 10 ∧
    atIndex (Lower.execList scalarSetup s) = s.x 11+1 ∧
    atSource (Lower.execList scalarSetup s) = s.mem.readLE (s.x 6+8424) 8 ∧
    atCapacity (Lower.execList scalarSetup s) = s.mem.readLE (s.x 6+8432) 8 ∧
    (Lower.execList scalarSetup s).mem.readLE (s.x 6+8400) 8 = s.x 11 ∧
    (Lower.execList scalarSetup s).mem.readLE (s.x 6+8392) 8 = s.x 10 := by
  rw [scalar_setup_split,Lower.execList_append]
  apply scalar_setup_aux s (Lower.execList (sourceSlice 26 9) s) _ nowrap
  · simpa only [BitVec.ofNat_eq_ofNat] using helper_saves_fields s nowrap
  · simpa only [BitVec.ofNat_eq_ofNat] using scalar_arg_fields (Lower.execList (sourceSlice 26 9) s)

#print axioms scalar_setup_fields
end SDscan.Split.HelperIdent
