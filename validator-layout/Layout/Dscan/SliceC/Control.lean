import Layout.Dscan.SliceC.Semantics

/-! [inferred] The local checker gives matching flow tests and bounded
successor edges. No whole-image pilot acceptance premise is used.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive flow behavior from the checked words and the actual typed operands.
-/
namespace Layout.Dscan.SliceC
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

def Matching (c : Certificate) (o n : Nat) : Instr → Instr → Prop
  | .branch false off, .branch false off' => codeTarget c (4*o) (4*n) off off' = true
  | .branchCond cond off, .branchCond cond' off' =>
    cond = cond' ∧ codeTarget c (4*o) (4*n) off off' = true
  | .compareBranch w nz rt off, .compareBranch w' nz' rt' off' =>
    w = w' ∧ nz = nz' ∧ rt = rt' ∧ codeTarget c (4*o) (4*n) off off' = true
  | .testBranch nz rt bit off, .testBranch nz' rt' bit' off' =>
    nz = nz' ∧ rt = rt' ∧ bit = bit' ∧ codeTarget c (4*o) (4*n) off off' = true
  | _, _ => False

theorem instruction_matching (c : Certificate) (old new : Array (BitVec 32))
    (o n : Nat) (i : Instr) (flow : stepClass i = .flow)
    (decoded : old[o]?.bind decode = some i)
    (checked : instruction c old new o n = true) :
    ∃ j, new[n]?.bind decode = some j ∧ Matching c o n i j := by
  cases ho : old[o]? with
  | none => simp [ho] at decoded
  | some a =>
    have da : decode a = some i := by simpa [ho] using decoded
    cases hn : new[n]? with
    | none => simp [instruction,ho,hn] at checked
    | some b =>
      unfold instruction at checked
      rw [ho,hn] at checked
      dsimp only at checked
      rw [da] at checked
      cases dj : decode b with
      | none =>
        rw [dj] at checked
        cases i <;> contradiction
      | some j =>
        rw [dj] at checked
        refine ⟨j,by simp [dj],?_⟩
        cases i <;> cases j <;>
          simp_all [ordinary,Matching,stepClass,beq_iff_eq,and_assoc]
        case branch.branch link off link' off' =>
          cases link <;> cases link' <;> simp_all

/-- [inferred] A single Boolean selects both concrete successors. For B it is always
true; otherwise the frozen typing contract supplies every tested data value. -/
theorem matching_execution {c : Candidate}
    {resume : Addr → Addr → Prop} {oldPool newPool : Addr}
    {memory : Mem → Mem → Prop}
    (o n : Nat) (i j : Instr)
    (matched : Matching c.map o n i j) (env : AddressUse.Env)
    (typed : siteCheck env i = true)
    (s t : Arm64.State)
    (related : AddressUse.Related resume oldPool newPool memory env s t) :
    ∃ (off off' : Addr) (take : Bool), stepClass j = .flow ∧
      (Arm64.exec i s).pc = (if take then s.pc+off else s.pc+4) ∧
      (Arm64.exec j t).pc = (if take then t.pc+off' else t.pc+4) ∧
      codeTarget c.map (4*o) (4*n) off off' = true ∧
      (take = false → conditional i = true) := by
  cases i <;> cases j <;> simp only [Matching] at matched <;> try contradiction
  case branch.branch link off link' off' =>
    cases link <;> cases link' <;> simp only at matched <;> try contradiction
    exact ⟨off,off',true,rfl,rfl,rfl,matched,by simp⟩
  case branchCond.branchCond cond off cond' off' =>
    obtain ⟨rfl,target⟩ := matched
    refine ⟨off,off',condition s.flags cond,rfl,rfl,?_,target,by simp [conditional]⟩
    simp only [Arm64.exec,related.flags]
  case compareBranch.compareBranch w nz rt off w' nz' rt' off' =>
    obtain ⟨rfl,rfl,rfl,target⟩ := matched
    have data : tag env rt = .data := by
      simpa [siteCheck,site,checkRule] using typed
    have values := related.read_width rt data w
    refine ⟨off,off',(s.read w rt != 0) == nz,rfl,rfl,?_,target,by simp [conditional]⟩
    simp only [Arm64.exec,values]
  case testBranch.testBranch nz rt bit off nz' rt' bit' off' =>
    obtain ⟨rfl,rfl,rfl,target⟩ := matched
    have data : tag env rt = .data := by
      simpa [siteCheck,site,checkRule] using typed
    have values := related.read_data rt data
    refine ⟨off,off',(s.readX rt).getLsbD bit == nz,rfl,rfl,?_,target,by simp [conditional]⟩
    simp only [Arm64.exec,values]

end Layout.Dscan.SliceC
