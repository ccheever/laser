import Validator.Lower.Utf8LayerLinear

/-!
[inferred] Bottom tests consume source fuel once per iteration. The two physical
latches test the same post-body condition; only the false ASCII exit executes B.
The loop rule carries arbitrary local certificates, including image locations and
read bounds, without assuming them from a successful source execution.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — structured bottom-tested loops.
-/
namespace Validator.Lower.Utf8Layer
open Showcase
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def Simple : FragmentExt.Stmt → Bool
  | .skip | .inst _ => true
  | .seq a b | .ite _ a b | .bitIf _ _ a b => Simple a && Simple b
  | _ => false

def eval : FragmentExt.Stmt → Showcase.State → Showcase.State
  | .inst i, s => i.eval s
  | .seq a b, s => eval b (eval a s)
  | .ite c a b, s => if c.eval s then eval a s else eval b s
  | .bitIf r k a b, s => if (s.x r).getLsbD k.val then eval a s else eval b s
  | _, s => s

theorem simple_exec (p : FragmentExt.Stmt) (h : Simple p = true) (f : Nat) (s : Showcase.State) :
    FragmentExt.exec f p s = some (eval p s) := by
  induction p generalizing s with
  | skip => simp only [FragmentExt.exec, eval]
  | inst _ => simp only [FragmentExt.exec, eval]
  | seq a b ia ib =>
    have hs : Simple a = true ∧ Simple b = true := by simpa [Simple] using h
    simp [FragmentExt.exec, eval, ia hs.1, ib hs.2]
  | ite c a b ia ib =>
    have hs : Simple a = true ∧ Simple b = true := by simpa [Simple] using h
    cases hc : c.eval s <;> simp [FragmentExt.exec, eval, hc, ia hs.1, ib hs.2]
  | bitIf r k a b ia ib =>
    have hs : Simple a = true ∧ Simple b = true := by simpa [Simple] using h
    simp only [FragmentExt.exec, eval]
    split <;> simp [ia hs.1, ib hs.2]
  | _ => simp [Simple] at h

def Certified (P : Arm64.Instr → Arm64.State → Prop) : List Arm64.Instr → Arm64.State → Prop
  | [], _ => True
  | i::xs, s => P i s ∧ Certified P xs (Arm64.exec i s)

@[simp] theorem certified_append (P : Arm64.Instr → Arm64.State → Prop)
    (xs ys : List Arm64.Instr) (s : Arm64.State) :
    Certified P (xs++ys) s ↔ Certified P xs s ∧ Certified P ys (execList xs s) := by
  induction xs generalizing s with
  | nil => simp [Certified]
  | cons i xs ih => simp [Certified, ih, and_assoc]

@[simp] theorem branch_view (off : Addr) (s : Arm64.State) :
    view (Arm64.exec (.branch false off) s) = view s := rfl
@[simp] theorem branchCond_view (cc : BitVec 4) (off : Addr) (s : Arm64.State) :
    view (Arm64.exec (.branchCond cc off) s) = view s := rfl
@[simp] theorem testBranch_view (r : XReg) (k : Fin 64) (off : Addr) (s : Arm64.State) :
    view (Arm64.exec (.testBranch true (xr r) k.val off) s) = view s := rfl

theorem testBranch_pc (base : Addr) (pc dest : Nat) (r : XReg) (k : Fin 64)
    (s : Arm64.State) (hpc : s.pc = point base pc) :
    (Arm64.exec (.testBranch true (xr r) k.val (Utf8Layout.offset pc dest)) s).pc =
      point base (if ((view s).x r).getLsbD k.val then dest else pc+1) := by
  change (if (s.readX (xr r)).getLsbD k.val == true then _ else _) = _
  simp only [readX]
  cases hc : ((view s).x r).getLsbD k.val
  · simp only [hc, Bool.false_beq, Bool.not_true, Bool.false_eq_true, ↓reduceIte]
    rw [hpc]
    exact point_add base pc 1
  · simp only [hc, Bool.true_beq, ↓reduceIte]
    rw [hpc, relocate]

def latch (c : Cond) (pc back : Nat) : List Arm64.Instr :=
  [Utf8Layout.cmp c, .branchCond (Utf8Layout.cc c.op) (Utf8Layout.offset (pc+1) back)]

theorem latch_correct (base : Addr) (c : Cond) (pc back : Nat)
    (s : Arm64.State) (hpc : s.pc = point base pc) :
    view (execList (latch c pc back) s) = view s ∧
      (execList (latch c pc back) s).pc =
        point base (if c.eval (view s) then back else pc+2) := by
  have hc : (Arm64.exec (Utf8Layout.cmp c) s).pc = point base (pc+1) := by
    rw [show Utf8Layout.cmp c = Lower.cmp c from rfl, Lower.cmp_pc, hpc]
    simpa using point_add base pc 1
  simp only [latch, execList_cons, execList_nil, branchCond_view, cmp_view, true_and]
  rw [Lower.branchCond_pc, cmp_condition]
  cases ht : c.eval (view s)
  · simp only [ht, Bool.false_eq_true, ↓reduceIte]
    rw [hc]
    simp [point, Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]
  · simp only [ht, ↓reduceIte]
    rw [hc, relocate]

def duplicatedLatch (c : Cond) (pc back exit : Nat) (extraExit : Bool) (s : Arm64.State) :
    List Arm64.Instr :=
  latch c pc back ++ if extraExit && !c.eval (view s) then
    [.branch false (Utf8Layout.offset (pc+2) exit)] else []

theorem duplicated_latch_correct (base : Addr) (c : Cond) (pc back exit : Nat)
    (extraExit : Bool) (hfall : extraExit = false → pc+2 = exit)
    (s : Arm64.State) (hpc : s.pc = point base pc) :
    view (execList (duplicatedLatch c pc back exit extraExit s) s) = view s ∧
      (execList (duplicatedLatch c pc back exit extraExit s) s).pc =
        point base (if c.eval (view s) then back else exit) ∧
      (duplicatedLatch c pc back exit extraExit s).length ≤ 3 := by
  have hl := latch_correct base c pc back s hpc
  have hlen : (latch c pc back).length = 2 := rfl
  cases hx : extraExit <;> cases hc : c.eval (view s)
  all_goals simp only [hc, Bool.false_eq_true, ↓reduceIte] at hl
  all_goals simp only [duplicatedLatch, hc, Bool.not_false, Bool.not_true,
    Bool.and_false, Bool.and_true, Bool.false_and, Bool.true_and, Bool.false_eq_true,
    ↓reduceIte, execList_append, execList_nil, List.length_append, hlen,
    List.length_cons, List.length_nil]
  · exact ⟨hl.1, by simpa only [hfall hx] using hl.2, by omega⟩
  · exact ⟨hl.1, hl.2, by omega⟩
  · simp only [execList_cons, execList_nil, branch_view, hl.1, Lower.branch_pc,
      hl.2, relocate, true_and]
    decide
  · exact ⟨hl.1, hl.2, by omega⟩

theorem bottom_loop (P : Arm64.Instr → Arm64.State → Prop) (I : Arm64.State → Prop)
    (entry exit : Addr) (cost : Nat) (c : Cond) (b : FragmentExt.Stmt)
    (hb : Simple b = true)
    (body : ∀ s, s.pc = entry → I s → ∃ xs,
      view (execList xs s) = eval b (view s) ∧
      (execList xs s).pc = (if c.eval (eval b (view s)) then entry else exit) ∧
      xs.length ≤ cost ∧ Certified P xs s ∧
      (c.eval (eval b (view s)) = true → I (execList xs s)))
    (f : Nat) (s : Arm64.State) (t : Showcase.State)
    (hpc : s.pc = entry) (hi : I s)
    (he : FragmentExt.exec f (.doWhile c b) (view s) = some t) :
    ∃ xs, view (execList xs s) = t ∧ (execList xs s).pc = exit ∧
      xs.length ≤ cost*f ∧ Certified P xs s := by
  induction f generalizing s with
  | zero => simp [FragmentExt.exec] at he
  | succ f ih =>
    obtain ⟨xs,hv,hpc',hlen,hcert,hinv⟩ := body s hpc hi
    rw [FragmentExt.exec, simple_exec b hb] at he
    cases hc : c.eval (eval b (view s)) with
    | false =>
      have ht : eval b (view s) = t := by simpa [hc] using he
      refine ⟨xs,hv.trans ht,by simpa [hc] using hpc',?_,hcert⟩
      exact Nat.le_trans hlen (by rw [Nat.mul_succ]; omega)
    | true =>
      have he' : FragmentExt.exec f (.doWhile c b) (view (execList xs s)) = some t := by
        simpa [hc, hv] using he
      obtain ⟨ys,yv,ypc,ylen,ycert⟩ := ih (execList xs s)
        (by simpa [hc] using hpc') (hinv hc) he'
      refine ⟨xs++ys,by simpa using yv,by simpa using ypc,?_,?_⟩
      · simp only [List.length_append]
        rw [Nat.mul_succ]
        omega
      · exact certified_append P xs ys s |>.mpr ⟨hcert,ycert⟩

#print axioms duplicated_latch_correct
#print axioms bottom_loop
end Validator.Lower.Utf8Layer
