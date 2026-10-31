/- [observed] Local adaptation of the source-only descriptor monitor in the concurrent sc-dscan-helper worktree, 2026-10-31. Checked here independently; no other SDscan row module is imported. -/
import SDscan.Split.Line.ScalarTyping.TypeFlow
import STune.Split.Memory.PC

/-! [inferred] Actual source PCs follow the checked descriptor graph.
Saved return-set tags justify indirect returns; a host return cannot be a
further located instruction in the same admitted execution.
-- @ref LLP 0002.003#34-producers — discharge control edges against actual machine execution.
-/
namespace SDscan.Split.Line.ScalarTyping.Typing
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

 theorem coordinate_unique (base : Addr) (left right : Nat) (lb : left < 4359) (rb : right < 4359)
    (equal : base+BitVec.ofNat 64 (4*left) = base+BitVec.ofNat 64 (4*right)) : left = right :=
  STune.Split.Memory.PC.unique base left right (by omega) (by omega) equal

 theorem actual_successor (env : Environment) (index point : Nat) (ib : index < 4359) (pb : point < 4359)
    (s : Arm64.State) (i : Instr) (r : Row) (registers : Registers env r s)
    (checked : controlCheck index i r = true)
    (bounds : ∀ j ∈ next index i r, j < 4359)
    (pc : s.pc = env.input.imageBase+BitVec.ofNat 64 (4*index))
    (after : (Arm64.exec i s).pc = env.input.imageBase+BitVec.ofNat 64 (4*point))
    (host : ∀ j, j < 4359 → env.input.imageBase+BitVec.ofNat 64 (4*j) ≠ env.host) :
    point ∈ next index i r := by
  have located (j : Nat) (member : j ∈ next index i r)
      (actual : (Arm64.exec i s).pc = env.input.imageBase+BitVec.ofNat 64 (4*j)) :
      point ∈ next index i r := by
    have same := coordinate_unique env.input.imageBase point j pb (bounds j member) (after.symm.trans actual)
    rw [same]
    exact member
  have sequential (actual : (Arm64.exec i s).pc = s.pc+4)
      (member : index+1 ∈ next index i r) : point ∈ next index i r := by
    apply located (index+1) member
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
    apply located (branchPoint index offset) (by simp [next])
    change s.pc+offset = _
    rw [pc,BitVec.add_assoc,offsetEq]
  | branchCond condition offset =>
    have offsetEq := of_decide_eq_true checked
    change (if Arm64.condition s.flags condition then s.pc+offset else s.pc+4) = _ at after
    cases decision : Arm64.condition s.flags condition with
    | false =>
      apply sequential (by simp [Arm64.exec,decision]) (by simp [next])
    | true =>
      apply located (branchPoint index offset) (by simp [next])
      change (if Arm64.condition s.flags condition then s.pc+offset else s.pc+4) = _
      rw [decision]
      simp only [↓reduceIte]
      rw [pc,BitVec.add_assoc,offsetEq]
  | compareBranch width nonzero rt offset =>
    have offsetEq := of_decide_eq_true checked
    cases decision : ((s.read width rt != (0#width.bits)) == nonzero) with
    | false => apply sequential (by simp [Arm64.exec,decision]) (by simp [next])
    | true =>
      apply located (branchPoint index offset) (by simp [next])
      change (if ((s.read width rt != (0#width.bits)) == nonzero) then s.pc+offset else s.pc+4) = _
      rw [decision]
      simp only [↓reduceIte]
      rw [pc,BitVec.add_assoc,offsetEq]
  | testBranch nonzero rt bit offset =>
    have offsetEq := of_decide_eq_true checked
    cases decision : ((s.readX rt).getLsbD bit == nonzero) with
    | false => apply sequential (by simp [Arm64.exec,decision]) (by simp [next])
    | true =>
      apply located (branchPoint index offset) (by simp [next])
      change (if ((s.readX rt).getLsbD bit == nonzero) then s.pc+offset else s.pc+4) = _
      rw [decision]
      simp only [↓reduceIte]
      rw [pc,BitVec.add_assoc,offsetEq]
  | branchReg rn ret =>
    obtain ⟨rfl,rfl,lower,upper⟩ := of_decide_eq_true checked
    have typed := registers (30 : Fin 31)
    change Tag env (regType r 30) (s.x 30) at typed
    by_cases root : regType r 30 = 100
    · have returned : s.x 30 = env.host := by simpa [Tag,root] using typed
      change s.x 30 = _ at after
      exact False.elim (host point pb (after.symm.trans returned))
    · have value : ∃ j ∈ returnSites (regType r 30), s.x 30 = env.input.imageBase+BitVec.ofNat 64 (4*j) := by
        simpa only [Tag,if_neg (by omega : regType r 30 ≠ 0),if_neg (by omega : regType r 30 ≠ 1),
          if_neg (by omega : regType r 30 ≠ 2),if_neg (by omega : regType r 30 ≠ 3),if_neg root] using typed
      obtain ⟨j,member,value⟩ := value
      have nextEq : next index (.branchReg 30 true) r = returnSites (regType r 30) := by
        simp only [next,if_neg root]
      have nextMember : j ∈ next index (.branchReg 30 true) r := by rw [nextEq]; exact member
      apply located j nextMember
      exact value
  | _ => apply sequential rfl (by simp [next])

#print axioms actual_successor
end SDscan.Split.Line.ScalarTyping.Typing
