import Validator.Lower.ProgramCounter

/-!
[inferred] Fuel counts true loop tests, exactly as in Showcase.exec. The two
header instructions and backward branch are charged separately from the body.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — backward-branch simulation.
-/
namespace Validator.Lower
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000

def loopHead (c : Showcase.Cond) (body : Showcase.Stmt) : List Arm64.Instr :=
  [cmp c, .branchCond (condCode c.op ^^^ 1#4) (BitVec.ofNat 64 (4*(code body).length+8))]
def loopBack (body : Showcase.Stmt) : Arm64.Instr :=
  .branch false (-BitVec.ofNat 64 (4*(code body).length+8))

def loopNext (c : Showcase.Cond) (body : Showcase.Stmt) (s : Arm64.State) : Arm64.State :=
  let h := execList (loopHead c body) s
  execList (trace body h ++ [loopBack body]) h

def loopPath : Nat → Showcase.Cond → Showcase.Stmt → Arm64.State → Option (List Arm64.Instr)
  | f, c, b, s =>
    if c.eval (view s) then match f with
      | 0 => none
      | f+1 => (loopPath f c b (loopNext c b s)).map fun tail =>
          loopHead c b ++ trace b (execList (loopHead c b) s) ++ [loopBack b] ++ tail
    else some (loopHead c b)

@[simp] theorem loopHead_view (c : Showcase.Cond) (b : Showcase.Stmt) (s : Arm64.State) :
    view (execList (loopHead c b) s) = view s := head_view _ _ _

@[simp] theorem loopNext_view (c : Showcase.Cond) (b : Showcase.Stmt)
    (hb : loopFree b = true) (s : Arm64.State) :
    view (loopNext c b s) = eval b (view s) := by
  simp [loopNext, loopBack, trace_semantics b hb]

theorem loopNext_pc (c : Showcase.Cond) (b : Showcase.Stmt)
    (hb : loopFree b = true) (s : Arm64.State) (hc : c.eval (view s) = true) :
    (loopNext c b s).pc = s.pc := by
  let h := execList (loopHead c b) s
  unfold loopNext
  rw [execList_append]
  change (Arm64.exec (loopBack b) (execList (trace b h) h)).pc = s.pc
  rw [loopBack, branch_pc, trace_pc b hb]
  have hp : h.pc = s.pc+8 := by
    simpa [h, loopHead, hc] using (head_pc s c (BitVec.ofNat 64 (4*(code b).length+8)))
  rw [hp]
  have hh : (8 : Addr) + BitVec.ofNat 64 (4*(code b).length) = BitVec.ofNat 64 (4*(code b).length+8) := by
    rw [BitVec.ofNat_add, BitVec.add_comm]
    rfl
  rw [BitVec.add_assoc s.pc 8, hh, ← BitVec.sub_eq_add_neg, BitVec.add_sub_cancel]

theorem loop_simulation (c : Showcase.Cond) (b : Showcase.Stmt) (hb : loopFree b = true)
    (f : Nat) (s : Arm64.State) (t : Showcase.State)
    (he : Showcase.exec f (.while c b) (view s) = some t) :
    ∃ is, loopPath f c b s = some is ∧ view (execList is s) = t ∧
      (execList is s).pc = s.pc + BitVec.ofNat 64 (4*((code b).length+3)) ∧
      is.length ≤ ((code b).length+3)*f+2 := by
  induction f generalizing s with
  | zero =>
    cases hc : c.eval (view s) with
    | true => simp [Showcase.exec, hc] at he
    | false =>
      have ht : view s = t := by simpa [Showcase.exec, hc] using he
      refine ⟨loopHead c b, by simp [loopPath, hc], by simpa using ht, ?_, by simp [loopHead]⟩
      simp only [loopHead, head_pc, hc, Bool.false_eq_true, ↓reduceIte]
      have hh : 4 + (4*(code b).length+8) = 4*((code b).length+3) := by omega
      change s.pc + BitVec.ofNat 64 4 + BitVec.ofNat 64 (4*(code b).length+8) = _
      rw [BitVec.add_assoc, ← BitVec.ofNat_add, hh]
  | succ f ih =>
    cases hc : c.eval (view s) with
    | false =>
      have ht : view s = t := by simpa [Showcase.exec, hc] using he
      refine ⟨loopHead c b, by simp [loopPath, hc], by simpa using ht, ?_, by simp [loopHead]⟩
      simp only [loopHead, head_pc, hc, Bool.false_eq_true, ↓reduceIte]
      have hh : 4 + (4*(code b).length+8) = 4*((code b).length+3) := by omega
      change s.pc + BitVec.ofNat 64 4 + BitVec.ofNat 64 (4*(code b).length+8) = _
      rw [BitVec.add_assoc, ← BitVec.ofNat_add, hh]
    | true =>
      have hbody := trace_correct b hb f s
      rw [Showcase.exec, hc, hbody] at he
      have hn : Showcase.exec f (.while c b) (view (loopNext c b s)) = some t := by
        simpa [loopNext_view c b hb, trace_semantics b hb] using he
      obtain ⟨tail,ht,hv,hpc,hlen⟩ := ih (loopNext c b s) hn
      let is := loopHead c b ++ trace b (execList (loopHead c b) s) ++ [loopBack b] ++ tail
      have hx : execList is s = execList tail (loopNext c b s) := by simp [is, loopNext]
      refine ⟨is, by simp [loopPath, hc, ht, is], hx ▸ hv, ?_, ?_⟩
      · rw [hx, hpc, loopNext_pc c b hb s hc]
      · have hl : (trace b (execList (loopHead c b) s)).length ≤ (code b).length := by
          exact trace_length b hb _
        simp only [is, List.length_append, loopHead, List.length_cons, List.length_nil] at *
        rw [Nat.mul_succ]
        omega

end Validator.Lower
