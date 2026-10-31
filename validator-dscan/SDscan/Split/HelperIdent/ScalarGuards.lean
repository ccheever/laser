import SDscan.Split.HelperIdent.CopyParts

/-! [inferred] Scalar helper guard, byte load, classifier branch, hyphen test
and one-byte backedge. These are literal predecessor instructions.
-- @ref LLP 0002.003#34-producers — compare both scan implementations against the same least-boundary predicate.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SShape.Split.Values SShape.Split.Values.Asm SShape.Split.Values.ProjectionAsm SShape.Split.Values.Scan
set_option maxRecDepth 1000000
set_option maxHeartbeats 2000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarGuard : List Instr := [one_target_instruction% 1832,one_target_instruction% 1833,one_target_instruction% 1834]
def scalarLoad : List Instr := [one_target_instruction% 1835,one_target_instruction% 1836]
def scalarInvert : List Instr := [one_target_instruction% 1848,one_target_instruction% 1849]
def scalarClassify : List Instr := scalarWord++scalarInvert++[one_target_instruction% 1850]
def scalarHyphen : List Instr := [one_target_instruction% 1851,one_target_instruction% 1852,one_target_instruction% 1853]
def scalarIncrement : List Instr := [one_target_instruction% 1886,one_target_instruction% 1887,one_target_instruction% 1888]

 theorem raw_readonly (code : List Instr) (s : Arm64.State) (checked : code.all readOnly = true) :
    (Lower.execList code s).mem = s.mem := by
  induction code generalizing s with
  | nil => rfl
  | cons i rest ih =>
    simp only [List.all_cons,Bool.and_eq_true] at checked
    exact (ih (Arm64.exec i s) checked.2).trans (readOnly_memory i s checked.1)

 theorem scalar_guard_fields (s : Arm64.State) :
    (Lower.execList scalarGuard s).x 10 = s.x 10 ∧
    (Lower.execList scalarGuard s).x 11 = s.x 11 ∧
    (Lower.execList scalarGuard s).mem = s.mem ∧
    (Lower.execList scalarGuard s).pc =
      if (s.x 10).toNat ≤ (s.x 11).toNat then s.pc+228 else s.pc+12 := by
  refine ⟨SClean.RegisterPath.lower scalarGuard 10 s (by decide +kernel),
    SClean.RegisterPath.lower scalarGuard 11 s (by decide +kernel),raw_readonly scalarGuard s (by decide +kernel),?_⟩
  simp only [scalarGuard,Lower.execList_cons,Lower.execList_nil,orr_reg_r,cmp_reg_bits,Lower.exec_branchCond,
    State.readX,State.writeX,BitVec.reduceToNat,Nat.reduceLT,↓reduceDIte,↓reduceIte]
  simp only [cond2_bits]
  simp [Fin.instOfNat,Fin.ofNat,Nat.reduceMod]
  split <;> simp only [BitVec.add_assoc] <;> rfl

 theorem scalar_load_fields (s : Arm64.State) :
    (Lower.execList scalarLoad s).x 12 =
      (s.mem.readLE (s.mem.readLE (s.x 6+8424) 8+s.x 11) 1).setWidth 64 ∧
    (Lower.execList scalarLoad s).x 6 = s.x 6 ∧
    (Lower.execList scalarLoad s).x 10 = s.x 10 ∧
    (Lower.execList scalarLoad s).x 11 = s.x 11 ∧
    (Lower.execList scalarLoad s).mem = s.mem ∧ (Lower.execList scalarLoad s).pc = s.pc+8 := by
  refine ⟨?_,SClean.RegisterPath.lower scalarLoad 6 s (by decide +kernel),
    SClean.RegisterPath.lower scalarLoad 10 s (by decide +kernel),SClean.RegisterPath.lower scalarLoad 11 s (by decide +kernel),
    raw_readonly scalarLoad s (by decide +kernel),?_⟩
  · simp [scalarLoad,Lower.execList,Arm64.execMemory,Arm64.address,Arm64.writeback,State.readX,State.writeX,
      Arm64.extend,Arm64.Size.bytes,Fin.instOfNat,Fin.ofNat,Nat.reduceMod,show (12 : Fin 31).val = 12 from rfl]
  · have pc := Recipe.linear_pc scalarLoad s (by decide +kernel)
    exact pc

 theorem scalar_invert_value (s : Arm64.State) : (Lower.execList scalarInvert s).x 0 = s.x 0 ^^^ (1#64) := by
  simp only [scalarInvert,Lower.execList_cons,Lower.execList_nil,constant_r,eor_x,
    State.readX,State.writeX,BitVec.reduceToNat,Nat.reduceLT,↓reduceDIte,↓reduceIte]
  rfl

 theorem scalar_cbz_pc (s : Arm64.State) (offset : Addr) :
    (Arm64.exec (.compareBranch .x64 false (0#5) offset) s).pc =
      if s.x 0 = 0 then s.pc+offset else s.pc+4 := by
  by_cases zero : s.x 0 = 0
  · simp [Arm64.exec,State.read,State.readX,Arm64.Width.bits,zero]
  · simp [Arm64.exec,State.read,State.readX,Arm64.Width.bits,zero]

 theorem scalar_classify_pc_aux (s word inverted : Arm64.State)
    (ew : Lower.execList scalarWord s = word) (ei : Lower.execList scalarInvert word = inverted) :
    (Lower.execList scalarClassify s).pc = if foldedWord (s.x 12) then s.pc+196 else s.pc+56 := by
  have w0 : word.x 0 = if foldedWord (s.x 12) then 1 else 0 := by
    rw [←ew]
    exact scalar_word_value s
  have r0 : inverted.x 0 = (if foldedWord (s.x 12) then 1 else 0) ^^^ (1#64) := by
    rw [←ei,scalar_invert_value,w0]
  have wp : word.pc = s.pc+44 := by
    rw [←ew]
    exact Recipe.linear_pc scalarWord s (by decide +kernel)
  have ip : inverted.pc = word.pc+8 := by
    rw [←ei]
    exact Recipe.linear_pc scalarInvert word (by decide +kernel)
  unfold scalarClassify
  rw [Lower.execList_append,Lower.execList_append,ew,ei]
  change (Arm64.exec (.compareBranch .x64 false (0#5) (144#64)) inverted).pc = _
  rw [scalar_cbz_pc,r0,ip,wp]
  cases predicate : foldedWord (s.x 12) <;>
    simp [predicate,BitVec.reduceXOr,BitVec.add_assoc]

 theorem scalar_classify_fields (s : Arm64.State) :
    (Lower.execList scalarClassify s).x 10 = s.x 10 ∧
    (Lower.execList scalarClassify s).x 11 = s.x 11 ∧
    (Lower.execList scalarClassify s).x 12 = s.x 12 ∧
    (Lower.execList scalarClassify s).mem = s.mem ∧
    (Lower.execList scalarClassify s).pc =
      if foldedWord (s.x 12) then s.pc+196 else s.pc+56 := by
  exact ⟨SClean.RegisterPath.lower scalarClassify 10 s (by decide +kernel),
    SClean.RegisterPath.lower scalarClassify 11 s (by decide +kernel),
    SClean.RegisterPath.lower scalarClassify 12 s (by decide +kernel),raw_readonly scalarClassify s (by decide +kernel),
    scalar_classify_pc_aux s (Lower.execList scalarWord s) (Lower.execList scalarInvert (Lower.execList scalarWord s)) rfl rfl⟩

 theorem scalar_hyphen_pc_aux (s first compared : Arm64.State)
    (e0 : Arm64.exec (one_target_instruction% 1851) s = first)
    (e1 : Arm64.exec (one_target_instruction% 1852) first = compared) :
    (Lower.execList scalarHyphen s).pc = if s.x 12 = (45#64) then s.pc+12 else s.pc+132 := by
  have p0 := (congrArg Arm64.State.pc e0).symm
  have p1 := (congrArg Arm64.State.pc e1).symm
  have x0 := (congrArg (fun t : Arm64.State => t.x (12 : Fin 31)) e0).symm
  have f1 := (congrArg Arm64.State.flags e1).symm
  simp only [constant_x,constant_r,write_x,cmp_imm_flags,cmp_imm_r,cmp_imm_bits,show (12 : Fin 31).val = 12 from rfl,show (12 : Nat) ≠ 1 by decide,
    State.readX,Nat.reduceLT,BitVec.reduceToNat,↓reduceDIte,↓reduceIte] at p0 p1 x0 f1
  unfold scalarHyphen
  rw [Lower.execList_cons,e0,Lower.execList_cons,e1,Lower.execList_cons,Lower.execList_nil]
  change (if Arm64.condition compared.flags (1#4) then compared.pc+124#64 else compared.pc+4#64) = _
  rw [f1,p1,p0]
  change (if Arm64.condition (cmpFlags (first.x 12) (45#64)) (1#4) then _ else _) = _
  rw [x0,cond1_bits]
  by_cases same : s.x 12 = (45#64)
  · simp only [same,beq_self_eq_true,Bool.not_true,Bool.false_eq_true,↓reduceIte,BitVec.add_assoc]
    rfl
  · have neq : (s.x 12 != (45#64)) = true := by simpa only [bne_iff_ne] using same
    rw [neq]
    simp only [↓reduceIte,BitVec.add_assoc]
    rw [if_neg same]
    rfl

 theorem scalar_hyphen_fields (s : Arm64.State) :
    (Lower.execList scalarHyphen s).pc = if s.x 12 = (45#64) then s.pc+12 else s.pc+132 :=
  scalar_hyphen_pc_aux s (Arm64.exec (one_target_instruction% 1851) s)
    (Arm64.exec (one_target_instruction% 1852) (Arm64.exec (one_target_instruction% 1851) s)) rfl rfl

 theorem scalar_increment_fields (s : Arm64.State) :
    (Lower.execList scalarIncrement s).x 11 = s.x 11+1 ∧
    (Lower.execList scalarIncrement s).x 10 = s.x 10 ∧
    (Lower.execList scalarIncrement s).mem = s.mem ∧
    (Lower.execList scalarIncrement s).pc = s.pc-216 := by
  refine ⟨?_,SClean.RegisterPath.lower scalarIncrement 10 s (by decide +kernel),raw_readonly scalarIncrement s (by decide +kernel),?_⟩
  · simp only [scalarIncrement,Lower.execList_cons,Lower.execList_nil,add_imm_r,orr_reg_r,Lower.exec_branch,
      State.readX,State.writeX,BitVec.reduceToNat,Nat.reduceLT,↓reduceDIte,↓reduceIte]
    simp [Fin.instOfNat,Fin.ofNat,Nat.reduceMod,show (11 : Fin 31).val = 11 from rfl]
  · simp only [scalarIncrement,Lower.execList_cons,Lower.execList_nil,add_imm_r,orr_reg_r,Lower.exec_branch]
    simp only [BitVec.add_assoc]
    rw [BitVec.sub_eq_add_neg]
    rfl

#print axioms scalar_classify_fields
#print axioms scalar_increment_fields
end SDscan.Split.HelperIdent
