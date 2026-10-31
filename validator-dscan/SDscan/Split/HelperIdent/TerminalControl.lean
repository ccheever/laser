import SDscan.Split.HelperIdent.Ordinary
import SDscan.Split.HelperIdent.AtCallTransfer

/-! [inferred] The sole contextual exit is the root RET. Typed saved return
addresses keep every other return within the image.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — close the actual execution at its external return.
-/
namespace SDscan.Split.HelperIdent.Typing
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem edge_or_root (env : Environment) (index : Nat) (s : Arm64.State) (i : Instr) (r : Row)
    (registers : Registers env r s) (checked : controlCheck index i r = true)
    (pc : s.pc = env.input.imageBase+BitVec.ofNat 64 (4*index)) :
    (∃ point ∈ next index i r, (Arm64.exec i s).pc = env.input.imageBase+BitVec.ofNat 64 (4*point)) ∨
      (i = .branchReg 30 true ∧ regType r 30 = 100) := by
  have sequential (actual : (Arm64.exec i s).pc = s.pc+4)
      (member : index+1 ∈ next index i r) :
      (∃ point ∈ next index i r, (Arm64.exec i s).pc = env.input.imageBase+BitVec.ofNat 64 (4*point)) ∨
        (i = .branchReg 30 true ∧ regType r 30 = 100) := by
    left
    refine ⟨index+1,member,?_⟩
    rw [actual,pc,Nat.mul_add,BitVec.ofNat_add]
    bv_omega
  cases i with
  | branch link offset =>
    have offsetEq : BitVec.ofNat 64 (4*index)+offset = BitVec.ofNat 64 (4*branchPoint index offset) := by
      cases link with
      | false => exact of_decide_eq_true checked
      | true =>
        simp only [controlCheck,Bool.and_eq_true,decide_eq_true_eq] at checked
        exact checked.2
    left
    refine ⟨branchPoint index offset,by simp [next],?_⟩
    change s.pc+offset = _
    rw [pc,BitVec.add_assoc,offsetEq]
  | branchCond condition offset =>
    have offsetEq := of_decide_eq_true checked
    cases decision : Arm64.condition s.flags condition with
    | false => apply sequential (by simp [Arm64.exec,decision]) (by simp [next])
    | true =>
      left
      refine ⟨branchPoint index offset,by simp [next],?_⟩
      change (if Arm64.condition s.flags condition then s.pc+offset else s.pc+4) = _
      rw [decision]
      simp only [↓reduceIte]
      rw [pc,BitVec.add_assoc,offsetEq]
  | compareBranch width nonzero rt offset =>
    have offsetEq := of_decide_eq_true checked
    cases decision : ((s.read width rt != (0#width.bits)) == nonzero) with
    | false => apply sequential (by simp [Arm64.exec,decision]) (by simp [next])
    | true =>
      left
      refine ⟨branchPoint index offset,by simp [next],?_⟩
      change (if ((s.read width rt != (0#width.bits)) == nonzero) then s.pc+offset else s.pc+4) = _
      rw [decision]
      simp only [↓reduceIte]
      rw [pc,BitVec.add_assoc,offsetEq]
  | testBranch nonzero rt bit offset =>
    have offsetEq := of_decide_eq_true checked
    cases decision : ((s.readX rt).getLsbD bit == nonzero) with
    | false => apply sequential (by simp [Arm64.exec,decision]) (by simp [next])
    | true =>
      left
      refine ⟨branchPoint index offset,by simp [next],?_⟩
      change (if ((s.readX rt).getLsbD bit == nonzero) then s.pc+offset else s.pc+4) = _
      rw [decision]
      simp only [↓reduceIte]
      rw [pc,BitVec.add_assoc,offsetEq]
  | branchReg rn ret =>
    obtain ⟨rfl,rfl,lower,upper⟩ := of_decide_eq_true checked
    by_cases root : regType r 30 = 100
    · exact Or.inr ⟨rfl,root⟩
    · have typed := registers (30 : Fin 31)
      change Tag env (regType r 30) (s.x 30) at typed
      have value : ∃ j ∈ returnSites (regType r 30), s.x 30 = env.input.imageBase+BitVec.ofNat 64 (4*j) := by
        simpa only [Tag,if_neg (by omega : regType r 30 ≠ 0),if_neg (by omega : regType r 30 ≠ 1),
          if_neg (by omega : regType r 30 ≠ 2),if_neg (by omega : regType r 30 ≠ 3),if_neg root] using typed
      left
      obtain ⟨j,member,value⟩ := value
      refine ⟨j,?_,value⟩
      simpa only [next,if_neg root] using member
  | _ => apply sequential rfl (by simp [next])

 theorem typed_exit (run : Run 0) (index : Nat) (s : FragmentV1Machine.State)
    (typed : At (environment run) index s)
    (returned : (Arm64.exec (instruction index) s.machine).pc = run.target.machine.x 30) : index = 1062 := by
  have checked := row_checked index typed.bound typed.reached
  have edge := edge_or_root (environment run) index s.machine (instruction index) (row index) typed.registers checked.2.2.2.2.2.1 typed.pc
  rcases edge with inside | root
  · obtain ⟨point,member,pc⟩ := inside
    have bound := (checked.2.2.2.2.2.2.2 point (checked.2.2.2.2.2.2.1 point member)).1
    exact False.elim (host_outside run point bound (pc.symm.trans returned))
  · have finite : ∀ j : Fin 4359, (row j.val).reachable = true →
        instruction j.val = .branchReg 30 true → regType (row j.val) 30 = 100 → j.val = 1062 := by decide +kernel
    exact finite ⟨index,typed.bound⟩ typed.reached root.1 root.2

#print axioms typed_exit
end SDscan.Split.HelperIdent.Typing
