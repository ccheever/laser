-- @ref LLP 0049.017.014#chunk-contracts
import O2.Induction
import Roll

namespace StageISA
open O2.ISA Arm64
set_option maxHeartbeats 1600000

-- The public ABI uses w1 and w3. Their high halves are unconstrained.
def len (s : K) := Staging.count (s.x 1)
def accept (s : K) := len s ≤ Staging.count (s.x 3) ∧ len s % 2 = 0
instance (s : K) : Decidable (accept s) := by unfold accept; infer_instance

def kept (pair : Bool) (s t : K) :=
  t.sp = s.sp ∧ ∀ i, i ≠ 0 → i ≠ 1 → i ≠ 2 → i ≠ 8 → (i ≠ 9 ∨ pair = false) →
    t.x i = s.x i

theorem kept.refl (p : Bool) (s : K) : kept p s s :=
  ⟨rfl,fun _ _ _ _ _ _ => rfl⟩

theorem kept.thenKeep {p s t u} (a : kept p s t) (b : kept p t u) : kept p s u :=
  ⟨b.1.trans a.1,fun i h k l m n => (b.2 i h k l m n).trans (a.2 i h k l m n)⟩

theorem kept.slot {p s t} (a : kept p s t) : t.x 4 = s.x 4 :=
  a.2 4 (by decide) (by decide) (by decide) (by decide) (.inl (by decide))

structure Start (w : List I) : Prop where
  cmp : CorrectAt w 0 (.addSubShift .W32 .SUBS .xzr (.gpr 3) (.gpr 1) .LSL 0)
  lo : CorrectAt w 1 (.bCond .CC 56)
  tst : CorrectAt w 2 (.logicalImm .W32 .ANDS .xzr (.gpr 1) 4294967297)
  odd : CorrectAt w 3 (.bCond .NE 48)
  zero : CorrectAt w 4 (.cbz .W32 false (.gpr 1) 28)

def capacity (s : K) := s.compare (s.w 3) (s.w 1)
def tested (s : K) : K :=
  let v := low (narrow (s.x 1) &&& 4294967297)
  {s with flags := ⟨v.msb,v == 0,false,false⟩}

theorem testZ (s : K) : (tested s).flags.z = decide (len s % 2 = 0) := by
  have mask (x : U) : low (narrow x &&& 4294967297) = low x &&& 1 := by
    unfold narrow widen low; bv_decide
  change (low (narrow (s.x 1) &&& 4294967297) == 0) = _
  rw [mask]
  apply Bool.eq_iff_iff.mpr
  rw [beq_iff_eq,decide_eq_true_iff,←BitVec.toNat_inj,BitVec.toNat_and]
  change (s.w 1).toNat &&& 1 = 0 ↔ _
  rw [Nat.and_one_is_mod,len,Staging.width]
  rfl

theorem zeroTest (s : K) : (narrow (s.x 1) == 0) = decide (len s = 0) := by
  apply Bool.eq_iff_iff.mpr
  rw [beq_iff_eq,decide_eq_true_iff,←BitVec.toNat_inj]
  rfl

variable {w : List I}

theorem start (g : Start w) (s : K) :
    ∃ f, Leg w 0 s (some (if accept s then if len s = 0 then 11 else 5 else 15))
      {s with flags := f} := by
  have cmp : Leg w 0 s (some 1) (capacity s) := by
    apply along g.cmp
    refine flags (diff (low (narrow (s.x 3))) (low (widen (low (narrow (s.x 1)) <<< 0))))
      (fun _ _ => rfl) ?_
    simp only [narrow,lowWiden,BitVec.shiftLeft_zero]
    rfl
  have lo := branch (j:=15) (s:=capacity s) _ (!(capacity s).flags.c) g.lo
    (by rfl) (fun _ _ => rfl)
  have c : (capacity s).flags.c = decide (len s ≤ Staging.count (s.x 3)) := by
    rw [len,Staging.width,Staging.width]
    exact diffC _ _
  rw [c] at lo
  unfold accept
  by_cases ok : len s ≤ Staging.count (s.x 3)
  · simp only [decide_eq_true ok,Bool.not_true,Bool.false_eq_true,ite_false] at lo
    have tst : Leg w 2 (capacity s) (some 3) (tested s) := along g.tst (fun _ _ => rfl)
    have odd := branch (j:=15) (s:=tested s) _ (!(tested s).flags.z) g.odd
      (by rfl) (fun _ _ => rfl)
    rw [testZ] at odd
    by_cases even : len s % 2 = 0
    · simp only [decide_eq_true even,Bool.not_true,Bool.false_eq_true,ite_false] at odd
      have z := branch (j:=11) (s:=tested s) _ (narrow (s.x 1) == 0) g.zero
        (by rfl) (fun _ _ => rfl)
      simp only [zeroTest,decide_eq_true_eq] at z
      rw [ite_eq_left ⟨ok,even⟩]
      exact ⟨_,cmp.next (lo.next (tst.next (odd.next z)))⟩
    simp only [decide_eq_false even,Bool.not_false,ite_true] at odd
    rw [ite_eq_right (fun h => even h.2)]
    exact ⟨_,cmp.next (lo.next (tst.next odd))⟩
  simp only [decide_eq_false ok,Bool.not_false,ite_true] at lo
  rw [ite_eq_right (fun h => ok h.1)]
  exact ⟨_,cmp.next lo⟩

structure Exit (w : List I) (i : Nat) (v : BitVec 16) : Prop where
  answer : CorrectAt w i (.moveWide .W64 .MOVZ (.gpr 8) v 0)
  store : CorrectAt w (i+1) (.str .X64 (.gpr 8) (.Offset (.gpr 4) 0))
  clear : CorrectAt w (i+2) (.moveWide .W32 .MOVZ (.gpr 0) 0 0)
  ret : CorrectAt w (i+3) (.ret (.gpr 30))

structure Return (p : Bool) (s t : K) (m : O2.ISA.Mem) (v : U) : Prop where
  frame : kept p s t
  status : t.x 0 = 0
  fixed : Stable s.mem t.mem
  image : t.mem = m.write64 (s.x 4) v

theorem finish {i v} (e : Exit w i v) (p : Bool) (s : K) (wr : s.mem.canWrite (s.x 4) 8) :
    ∃ t, Leg w i s none t ∧ Return p s t s.mem (v.zeroExtend 64) := by
  let a := s.set 8 (v.zeroExtend 64)
  let b := {a with mem := s.mem.write64 (s.x 4) (v.zeroExtend 64)}
  let t := b.set 0 0
  have put : Leg w i s (some (i+1)) a := by
    apply along e.answer
    refine result (v.zeroExtend 64 <<< 0) (fun _ _ => rfl) (BitVec.shiftLeft_zero _)
  have st : Leg w (i+1) a (some (i+2)) b := by
    apply along e.store
    intro q pc
    change (if !s.mem.canWrite (s.x 4+0) 8 then _
      else K.place {a with mem := s.mem.write64 (s.x 4+0) (v.zeroExtend 64)} q (pc+4)) = _
    rw [show s.x 4+0 = s.x 4 from BitVec.add_zero _,wr]
    rfl
  have clear : Leg w (i+2) b (some (i+3)) t := along e.clear (fun _ _ => rfl)
  have ret : Leg w (i+3) t none t := returning e.ret (fun _ _ => rfl)
  have stable := stable64 _ _ (v.zeroExtend 64) wr
  refine ⟨t,put.next (st.thenAt (clear.next ret) stable.loaded),⟨rfl,?_⟩,rfl,stable,rfl⟩
  intro r h _ _ g _
  simp only [t,b,a,K.x,K.set,RegFile.read,RegFile.write,ite_eq_right h,ite_eq_right g]

end StageISA
