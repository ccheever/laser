import SShape.Split.Values.MacroPaths

-- @ref LLP 0002.003#34-producers — interpret the complete arithmetic predicates on actual arbitrary word inputs.
namespace SShape.Split.Values.MacroTarget
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Asm
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def letters (src dst : Fin 31) : List Instr := [
  .logical .x64 .orr false 17 (Recipe.reg src) (.imm 32),
  .addSub .x64 true false 17 17 (.imm 97),
  .addSub .x64 true true 31 17 (.imm 25),
  .select .x64 .csinc (Recipe.reg dst) 31 31 8,
  .addSub .x64 true true 31 (Recipe.reg src) (.imm 95),
  .select .x64 .csinc 17 31 31 1,
  .logical .x64 .orr false (Recipe.reg dst) (Recipe.reg dst) (.shifted 17 .lsl 0)]

def word (src dst : Fin 31) : List Instr := (letters src dst).take 4 ++ [
  .addSub .x64 true false 17 (Recipe.reg src) (.imm 48),
  .addSub .x64 true true 31 17 (.imm 9),
  .select .x64 .csinc 17 31 31 8,
  .logical .x64 .orr false (Recipe.reg dst) (Recipe.reg dst) (.shifted 17 .lsl 0)] ++ (letters src dst).drop 4

theorem letters_value (state : Arm64.State) (src dst : Fin 31)
    (different : src ≠ dst) (sourceScratch : src ≠ 17) (destScratch : dst ≠ 17) :
    (Lower.execList (letters src dst) state).x dst = if foldedInitial (state.x src) then 1 else 0 := by
  have sd : src.val ≠ dst.val := fun same => different (Fin.ext same)
  have st : src.val ≠ 17 := fun same => sourceScratch (Fin.ext same)
  have dt : dst.val ≠ 17 := fun same => destScratch (Fin.ext same)
  simp only [letters,Lower.execList_cons,Lower.execList_nil,
    orr_imm_r,sub_imm_r,cmp_imm_r,select_zero_r,orr_reg_r,
    State.writeX,State.readX,Recipe.reg_toNat,Fin.eta,
    show (17 : Reg).toNat = 17 from rfl,src.isLt,dst.isLt,sd,st,dt,
    ↓reduceDIte,↓reduceIte,Nat.reduceLT,cond8,cond1,word_ule,word_eq,
    word_or,foldedInitial]

theorem word_value (state : Arm64.State) (src dst : Fin 31)
    (different : src ≠ dst) (sourceScratch : src ≠ 17) (destScratch : dst ≠ 17) :
    (Lower.execList (word src dst) state).x dst = if foldedWord (state.x src) then 1 else 0 := by
  have sd : src.val ≠ dst.val := fun same => different (Fin.ext same)
  have st : src.val ≠ 17 := fun same => sourceScratch (Fin.ext same)
  have dt : dst.val ≠ 17 := fun same => destScratch (Fin.ext same)
  simp only [word,letters,List.take_succ_cons,List.take_zero,List.drop_succ_cons,List.drop_zero,
    List.cons_append,List.nil_append,Lower.execList_cons,Lower.execList_nil,
    orr_imm_r,sub_imm_r,cmp_imm_r,select_zero_r,orr_reg_r,
    State.writeX,State.readX,Recipe.reg_toNat,Fin.eta,
    show (17 : Reg).toNat = 17 from rfl,src.isLt,dst.isLt,sd,st,dt,
    ↓reduceDIte,↓reduceIte,Nat.reduceLT,cond8,cond1,word_ule,word_eq,
    word_or,foldedWord]

theorem target0 : Certificate.emitted 3362 = letters 12 0 := by decide +kernel
theorem target1 : Certificate.emitted 3390 = word 4 0 := by decide +kernel
theorem target2 : Certificate.emitted 1844 = word 12 0 := by decide +kernel
theorem target3 : Certificate.emitted 3934 = word 4 7 := by decide +kernel

end SShape.Split.Values.MacroTarget
