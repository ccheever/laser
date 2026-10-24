import Validator.Lower.Conditions

/-!
[inferred] Reusable straight-line composition and conditional layout. `trace`
chooses a path; `code` includes both conditional arms. `loopFree` excludes while
and relocated literal constants; Loops handles the former and vconst_correct_at
requires the latter's pool-value premise. Fetch derives availability from placement.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compositional simulation.
-/
namespace Validator.Lower
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000

theorem tbl_correct (d a b : Showcase.VReg) : Correct (.tbl d a b) := by
  intro s
  simp [lower, tbl_value, Showcase.Instr.eval]

theorem lower_correct (i : Showcase.Instr) : Correct i := by
  cases i with
  | mov d a => exact mov_correct d a
  | movWide d v k => exact movWide_correct d v k
  | bin op d a b =>
    cases op with
    | add => exact add_correct d a b
    | sub => exact sub_correct d a b
    | and => exact logic_correct .and (by decide) d a b (· &&& ·) (by intros; rfl)
    | or => exact logic_correct .orr (by decide) d a b (· ||| ·) (by intros; rfl)
    | xor => exact logic_correct .eor (by decide) d a b (· ^^^ ·) (by intros; rfl)
  | lsl d a k => exact lsl_correct d a k
  | lsr d a k => exact lsr_correct d a k
  | ctz d a => exact ctz_correct d a
  | select d c a b => exact select_correct d c a b
  | load width d a => exact load_correct width d a
  | store width r a => exact store_correct width r a
  | vload d a => exact vload_correct d a
  | vstore r a => exact vstore_correct r a
  | splat d b => exact splat_correct d b
  | dup d r => exact dup_correct d r
  | vbin op d a b => exact vbin_correct op d a b
  | vnot d a => exact vnot_correct d a
  | tbl d a b => exact tbl_correct d a b
  | shrn d a => exact shrn_correct d a
  | umov d a j => exact umov_correct d a j
  | vconst d v => exact vconst_correct d v
  | vshr d a k => exact vshr_correct d a k
  | vext d a b k => exact vext_correct d a b k

theorem lower_pc (i : Showcase.Instr) (s : Arm64.State) :
    (execList (lower i) s).pc = s.pc + BitVec.ofNat 64 (4*(lower i).length) := by
  cases i with
  | mov d a => cases a <;> simp [lower]
  | bin op d a b => cases op <;> cases b <;> simp [lower, logic, BitVec.add_assoc]
  | vbin op d a b => cases op <;> simp [lower]
  | vshr d a k => by_cases h : k.val = 0 <;> simp [lower, h]
  | _ => simp [lower, cmp, BitVec.add_assoc]

def loopFree : Showcase.Stmt → Bool
  | .while .. | .inst (.vconst ..) => false
  | .seq a b | .ite _ a b => loopFree a && loopFree b
  | _ => true

def isSkip : Showcase.Stmt → Bool | .skip => true | _ => false

/-- [inferred] Bypass the unconditional branch when the false arm is empty. -/
def code : Showcase.Stmt → List Arm64.Instr
  | .skip => []
  | .inst i => lower i
  | .seq a b => code a ++ code b
  | .ite c yes no =>
    if isSkip no then
      [cmp c, .branchCond (condCode c.op ^^^ 1#4) (BitVec.ofNat 64 (4*(code yes).length+4))] ++ code yes
    else
      [cmp c, .branchCond (condCode c.op ^^^ 1#4) (BitVec.ofNat 64 (4*(code yes).length+8))] ++
        code yes ++ [.branch false (BitVec.ofNat 64 (4*(code no).length+4))] ++ code no
  | .while .. => []

def trace : Showcase.Stmt → Arm64.State → List Arm64.Instr
  | .skip, _ => []
  | .inst i, _ => lower i
  | .seq a b, s => trace a s ++ trace b (execList (trace a s) s)
  | .ite c yes no, s =>
    if isSkip no then
      let head := [cmp c, Arm64.Instr.branchCond (condCode c.op ^^^ 1#4) (BitVec.ofNat 64 (4*(code yes).length+4))]
      head ++ if c.eval (view s) then trace yes (execList head s) else []
    else
      let head := [cmp c, Arm64.Instr.branchCond (condCode c.op ^^^ 1#4) (BitVec.ofNat 64 (4*(code yes).length+8))]
      head ++ if c.eval (view s) then
        trace yes (execList head s) ++ [.branch false (BitVec.ofNat 64 (4*(code no).length+4))]
      else trace no (execList head s)
  | .while .., _ => []

@[simp] theorem branch_view (s : Arm64.State) (link : Bool) (off : Addr) (h : link = false) :
    view (Arm64.exec (.branch link off) s) = view s := by simp [Arm64.exec, h]
@[simp] theorem branchCond_view (s : Arm64.State) (cond : BitVec 4) (off : Addr) :
    view (Arm64.exec (.branchCond cond off) s) = view s := rfl

@[simp] theorem head_view (s : Arm64.State) (c : Showcase.Cond) (off : Addr) :
    view (execList [cmp c, .branchCond (condCode c.op ^^^ 1#4) off] s) = view s := by
  simp [cmp_view]

def eval : Showcase.Stmt → Showcase.State → Showcase.State
  | .skip, s => s
  | .inst i, s => i.eval s
  | .seq a b, s => eval b (eval a s)
  | .ite c yes no, s => if c.eval s then eval yes s else eval no s
  | .while .., s => s

theorem trace_semantics (p : Showcase.Stmt) (h : loopFree p = true) (s : Arm64.State) :
    view (execList (trace p s) s) = eval p (view s) := by
  induction p generalizing s with
  | skip => rfl
  | inst i =>
    change view (execList (lower i) s) = i.eval (view s)
    have hi := lower_correct i
    cases i <;> first | exact hi s | simp [loopFree] at h
  | seq a b ia ib =>
    have hs : loopFree a = true ∧ loopFree b = true := by simpa [loopFree] using h
    simp only [trace, execList_append, eval, ia hs.1, ib hs.2]
  | ite c yes no iy ino =>
    have hs : loopFree yes = true ∧ loopFree no = true := by simpa [loopFree] using h
    specialize iy hs.1
    specialize ino hs.2
    cases no <;> rw [trace, eval] <;> simp only [isSkip, Bool.false_eq_true, ↓reduceIte] <;> cases hc : c.eval (view s)
    all_goals try simp only [Bool.false_eq_true, ↓reduceIte, execList_append,
      execList_nil, head_view, iy, ino]
    all_goals try simp only [execList_cons, execList_nil, branch_view, branchCond_view, cmp_view, iy]
    all_goals simp [eval]
  | «while» c body ih => contradiction

theorem eval_correct (p : Showcase.Stmt) (h : loopFree p = true) (fuel : Nat) (s : Showcase.State) :
    Showcase.exec fuel p s = some (eval p s) := by
  induction p generalizing s with
  | skip => simp [eval]
  | inst i => simp [eval]
  | seq a b ia ib =>
    have hs : loopFree a = true ∧ loopFree b = true := by simpa [loopFree] using h
    simp [eval, ia hs.1, ib hs.2]
  | ite c yes no iy ino =>
    have hs : loopFree yes = true ∧ loopFree no = true := by simpa [loopFree] using h
    cases hc : c.eval s <;> simp [eval, hc, iy hs.1, ino hs.2]
  | «while» => contradiction

theorem trace_correct (p : Showcase.Stmt) (h : loopFree p = true) (fuel : Nat) (s : Arm64.State) :
    Showcase.exec fuel p (view s) = some (view (execList (trace p s) s)) := by
  rw [trace_semantics p h, eval_correct p h]

theorem trace_length (p : Showcase.Stmt) (h : loopFree p = true) (s : Arm64.State) :
    (trace p s).length ≤ (code p).length := by
  induction p generalizing s with
  | skip => simp [trace, code]
  | inst i => simp [trace, code]
  | seq a b ia ib =>
    have hs : loopFree a = true ∧ loopFree b = true := by simpa [loopFree] using h
    simp only [trace, code, List.length_append]
    exact Nat.add_le_add (ia hs.1 _) (ib hs.2 _)
  | ite c yes no iy ino =>
    have hs : loopFree yes = true ∧ loopFree no = true := by simpa [loopFree] using h
    have hy := iy hs.1
    have hn := ino hs.2
    rw [trace, code]
    split <;> split <;> simp only [List.length_append, List.length_cons, List.length_nil]
    all_goals first
      | exact Nat.add_le_add_left (hy _) 2
      | have := hy (execList [cmp c, .branchCond (condCode c.op ^^^ 1#4)
            (BitVec.ofNat 64 (4*(code yes).length+8))] s); omega
      | have := hn (execList [cmp c, .branchCond (condCode c.op ^^^ 1#4)
            (BitVec.ofNat 64 (4*(code yes).length+8))] s); omega
      | omega
  | «while» => contradiction

#print axioms tbl_correct
#print axioms lower_correct
#print axioms lower_pc
#print axioms branch_view
#print axioms branchCond_view
#print axioms head_view
#print axioms trace_semantics
#print axioms eval_correct
#print axioms trace_correct
end Validator.Lower
