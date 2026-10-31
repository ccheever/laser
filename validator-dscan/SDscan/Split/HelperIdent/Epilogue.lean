import SDscan.Split.HelperIdent.Outside
import SDscan.Split.HelperIdent.AtSafety

/-! [inferred] The unchanged identifier epilogue stores its live cursor
result and restores its own saved return address. Dead private stores inside
the scalar body do not affect either home.
-- @ref LLP 0002.003#34-producers — join both helper bodies at the actual result and return interface.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
open SShape.Split.Values.Asm SShape.Split.Values.ProjectionAsm SShape.Split.Values.Scan
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
local instance : Inhabited Instr := ⟨.branch false 0⟩

def epilogue : List Instr := [one_target_instruction% 1889,one_target_instruction% 1890,
  one_target_instruction% 1891,one_target_instruction% 1892,one_target_instruction% 1893]
def epilogueCopies : List (Copy 3238) := [.move 0 11,.store 11 1055]
def epiSlice (offset count : Nat) : List Instr := (epilogue.drop offset).take count

theorem epilogue_code : epilogue = epilogueCopies.map Copy.instruction++[.branch false (4#64)]++
    [.memory true .x (30#5) (6#5) (.offset (8960#64))]++[.branchReg (30#5) true] := by decide +kernel

theorem epilogue_fields (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64) :
    (Lower.execList epilogue s).x 0 = s.x 11 ∧
    (Lower.execList epilogue s).x 30 = s.mem.readLE (s.x 6+(8960#64)) 8 ∧
    (Lower.execList epilogue s).mem = s.mem.writeLE (s.x 6+(8440#64)) 8 (s.x 11) ∧
    (Lower.execList epilogue s).pc = s.mem.readLE (s.x 6+(8960#64)) 8 := by
  have separate := frame_read_store_at (s.x 6) s.mem nowrap 8440 8960
    (by decide) (by decide) (by decide) (by decide) (s.x 11)
  rw [if_neg (by decide : (8440 : Nat) ≠ 8960)] at separate
  simp only [epilogue,Lower.execList_cons,Lower.execList_nil,orr_reg_r,store_x,load_x_state,
    Lower.exec_branch,at_ret,State.readX,State.writeX,BitVec.reduceToNat,Nat.reduceLT,↓reduceDIte,↓reduceIte]
  simp_all [show (30 : Fin 31).val = 30 from rfl]

def EpiInImage (image : Image) : Prop := ∀ j : Fin 5, image.intentions[1889+j.val]? = some epilogue[j.val]!

theorem epi_source_pin : ∀ j : Fin 5, SShape.Certificate.target (1889+j.val) = epilogue[j.val]! := by decide +kernel

theorem epi_in_source : EpiInImage SShape.shapedImage := by
  intro j
  rw [SShape.Lookup.target (1889+j.val) (by have := j.isLt; omega),epi_source_pin]

theorem epi_target_slice : ∀ j : Fin 5, targetCode.toList[61+j.val]? = some epilogue[j.val]! := by decide +kernel

theorem epi_in_target : EpiInImage localImage := by
  intro j
  have same : 1889+j.val = 1828+(61+j.val) := by omega
  rw [same,helper_lookup (61+j.val) (by have := j.isLt; omega)]
  exact epi_target_slice j

theorem epi_slice_located (image : Image) (pins : EpiInImage image) (length : image.intentions.length = 4359)
    (offset count : Nat) (inside : offset+count ≤ 5) (s : FragmentV1Machine.State)
    (linear : Recipe.linear (epiSlice offset count) = true)
    (pc : s.machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*(1889+offset))) :
    Word.Located image (epiSlice offset count) s := by
  apply Word.located_of_linear_slice image (epiSlice offset count) s (1889+offset) linear ?_ pc
  intro j bound
  have small : j < count := Nat.lt_of_lt_of_le bound (List.length_take_le _ _)
  rw [epiSlice,List.getElem?_take_of_lt small,List.getElem?_drop]
  have pin := pins ⟨offset+j,by omega⟩
  have same : epilogue[offset+j]? = some epilogue[offset+j]! := by
    exact (List.getElem?_eq_getElem (by change offset+j < 5; omega)).trans (congrArg some (getElem!_pos epilogue (offset+j) (by change offset+j < 5; omega)).symm)
  rw [Nat.add_assoc]
  exact pin.trans same.symm

theorem epilogue_located (image : Image) (pins : EpiInImage image) (length : image.intentions.length = 4359)
    (s : FragmentV1Machine.State) (pc : s.machine.pc = s.entry.input.imageBase+(7556#64)) : Word.Located image epilogue s := by
  have split : epilogue = epiSlice 0 2++[.branch false (4#64)]++epiSlice 3 1++[.branchReg (30#5) true] := by decide +kernel
  rw [split,Word.located_append,Word.located_append,Word.located_append]
  have first := epi_slice_located image pins length 0 2 (by decide) s (by decide +kernel) pc
  have pc1 : (Word.execute (epiSlice 0 2) s).machine.pc = s.entry.input.imageBase+(7564#64) := by
    rw [Word.execute_machine,Recipe.linear_pc _ s.machine (by decide +kernel),pc]
    change s.entry.input.imageBase+(7556#64)+(8#64) = _
    bv_omega
  have branch : Word.Located image [.branch false (4#64)] (Word.execute (epiSlice 0 2) s) :=
    ⟨⟨1891,by rw [length]; decide,pins ⟨2,by decide⟩,by rw [Word.execute_entry]; exact pc1⟩,trivial⟩
  have pc2 : (Word.execute (epiSlice 0 2++[.branch false (4#64)]) s).machine.pc = s.entry.input.imageBase+(7568#64) := by
    rw [Word.execute_append]
    change (Word.execute (epiSlice 0 2) s).machine.pc+(4#64) = _
    rw [pc1]
    bv_omega
  have load := epi_slice_located image pins length 3 1 (by decide) (Word.execute (epiSlice 0 2++[.branch false (4#64)]) s)
    (by decide +kernel) (by rw [Word.execute_entry]; exact pc2)
  refine ⟨⟨⟨first,branch⟩,load⟩,?_,trivial⟩
  refine ⟨1893,by rw [length]; decide,pins ⟨4,by decide⟩,?_⟩
  rw [Word.execute_append,Word.execute_machine,Recipe.linear_pc _ _ (by decide +kernel),pc2]
  simp only [Word.execute_entry]
  change s.entry.input.imageBase+(7568#64)+(4#64) = s.entry.input.imageBase+(7572#64)
  bv_omega

set_option backward.isDefEq.respectTransparency false in
theorem epilogue_safe (a : EntryInput) (s : FragmentV1Machine.State) (base : s.machine.x 6 = a.frames)
    (region : Recipe.frameRegion lexerS3 a ∈ s.entry.regions) (nowrap : a.frames.toNat+25904 ≤ 2^64)
    (savedLR : SlotInitialized s (a.frames+(8960#64))) : Word.Safe epilogue s := by
  rw [epilogue_code,Word.safe_append,Word.safe_append,Word.safe_append]
  have copies := SPromote.CopySafety.execute_safe lexerS3 a s epilogueCopies base region nowrap
    (by decide) (by decide +kernel) (by intro operation member; simp [epilogueCopies] at member; rcases member with rfl | rfl <;> trivial)
  have afterBase : (Word.execute (epilogueCopies.map Copy.instruction++[.branch false (4#64)]) s).machine.x 6 = a.frames := by
    rw [Word.execute_append]
    change (Word.execute (epilogueCopies.map Copy.instruction) s).machine.x 6 = _
    rw [Word.execute_machine,execute_base _ epilogueCopies (by decide +kernel),base]
  refine ⟨⟨⟨copies,noAccess_safe _ (by decide +kernel) _⟩,?_,trivial⟩,noAccess_safe _ (by decide +kernel) _⟩
  exact SPromote.Ghost.reload_safe lexerS3 a _ 30 8960 afterBase region nowrap (by decide)
    (fun byte bound => Word.execute_initialized _ s _ (savedLR byte bound))

#print axioms epilogue_fields
#print axioms epilogue_safe
end SDscan.Split.HelperIdent
