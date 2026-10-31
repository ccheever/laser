import SDscan.Split.Line.Prior.ByteAt.Prefix

/-! [inferred] Every byte-at path visits real source PCs, including its
unsigned guard, zero arm, load arm, saved-LR reload and matched return word.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — exclude early termination and zero holes in the callee prefix.
-/
namespace SDscan.Split.Line.Prior.ByteAt
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false
local instance : Inhabited Instr := ⟨.branch false 0⟩

def atWord (i : Nat) : Instr := atCode[i]!
def Follows (base : Addr) : List Nat → Arm64.State → Prop
  | [],_ => True
  | i::rest,s => s.pc = base+BitVec.ofNat 64 (4*i) ∧ Follows base rest (Arm64.exec (atWord i) s)

theorem follows_append (base : Addr) (left right : List Nat) (s : Arm64.State) :
    Follows base (left++right) s ↔ Follows base left s ∧
      Follows base right (Lower.execList (left.map atWord) s) := by
  induction left generalizing s with
  | nil => simp [Follows]
  | cons first rest ih => simp only [List.cons_append,Follows,List.map_cons,Lower.execList_cons,ih,and_assoc]

def headVisits : List Nat := [0,1,2,3,4,5]
def readVisits : List Nat := [6,7,8]
def zeroVisits : List Nat := [9]
def tailVisits : List Nat := [10,11,12,13,14]
def visits (inside : Bool) : List Nat := headVisits++(if inside then readVisits else zeroVisits)++tailVisits

theorem parts_pin : headVisits.map atWord = atHead ∧ readVisits.map atWord = atRead ∧
    zeroVisits.map atWord = atZero ∧ tailVisits.map atWord = atTail := by decide +kernel

theorem visit_code (inside : Bool) : (visits inside).map atWord = atPath inside := by
  cases inside <;> simp only [visits,atPath,Bool.false_eq_true,↓reduceIte,List.map_append,
    parts_pin.1,parts_pin.2.1,parts_pin.2.2.1,parts_pin.2.2.2]

theorem head_follows (base : Addr) (s : Arm64.State) (pc : s.pc = base) : Follows base headVisits s := by
  change s.pc = base+0 ∧ s.pc+4 = base+4 ∧ s.pc+4+4 = base+8 ∧
    s.pc+4+4+4 = base+12 ∧ s.pc+4+4+4+4 = base+16 ∧ s.pc+4+4+4+4+4 = base+20 ∧ True
  rw [pc]
  repeat' constructor
  all_goals bv_omega

theorem read_follows (base : Addr) (s : Arm64.State) (pc : s.pc = base+24) : Follows base readVisits s := by
  change s.pc = base+24 ∧ s.pc+4 = base+28 ∧ s.pc+4+4 = base+32 ∧ True
  rw [pc]
  repeat' constructor
  all_goals bv_omega

theorem zero_follows (base : Addr) (s : Arm64.State) (pc : s.pc = base+36) : Follows base zeroVisits s :=
  ⟨pc,trivial⟩

theorem tail_follows (base : Addr) (s : Arm64.State) (pc : s.pc = base+40) : Follows base tailVisits s := by
  change s.pc = base+40 ∧ s.pc+4 = base+44 ∧ s.pc+4+4 = base+48 ∧
    s.pc+4+4+4 = base+52 ∧ s.pc+4+4+4+4 = base+56 ∧ True
  rw [pc]
  repeat' constructor
  all_goals bv_omega

theorem path_follows (base : Addr) (s : Arm64.State) (pc : s.pc = base)
    (nowrap : (s.x 6).toNat+25904 ≤ 2^64) : Follows base (visits (atInside s)) s := by
  have head := at_head_fields s nowrap
  unfold visits
  rw [follows_append,follows_append]
  refine ⟨⟨head_follows base s pc,?_⟩,?_⟩
  · rw [parts_pin.1]
    cases inside : atInside s with
    | false =>
      have bound : ¬ (atIndex s).toNat < (atCapacity s).toNat := of_decide_eq_false inside
      apply zero_follows
      rw [head.2.2,if_pos (by omega),pc]
    | true =>
      have bound : (atIndex s).toNat < (atCapacity s).toNat := of_decide_eq_true inside
      apply read_follows
      rw [head.2.2,if_neg (by omega),pc]
  · rw [List.map_append,Lower.execList_append,parts_pin.1]
    apply tail_follows
    cases inside : atInside s with
    | false =>
      have bound : ¬ (atIndex s).toNat < (atCapacity s).toNat := of_decide_eq_false inside
      simp only [inside,Bool.false_eq_true,↓reduceIte,parts_pin.2.2.1]
      rw [(at_zero_fields _).2.2.2,head.2.2,if_pos (by omega),pc]
      bv_omega
    | true =>
      have bound : (atIndex s).toNat < (atCapacity s).toNat := of_decide_eq_true inside
      simp only [inside,↓reduceIte,parts_pin.2.1]
      rw [(at_read_fields _).2.2.2,head.2.2,if_neg (by omega),pc]
      bv_omega

#print axioms path_follows
end SDscan.Split.Line.Prior.ByteAt
