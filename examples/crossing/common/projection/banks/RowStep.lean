-- @ref LLP 0049.017.014#chunk-contracts
import FindRow
namespace FindRow
open O2.ISA Arm64
set_option maxHeartbeats 2400000
set_option maxRecDepth 8000

structure Body (w : List I) : Prop where
  fetch : CorrectAt w 6 (.ldr .W64 .X64 false (.gpr 9) (.RegOffset (.gpr 0) (.gpr 8) .UXTW 3))
  inc : CorrectAt w 7 (.addSubImm .W32 .ADD (.gpr 8) (.gpr 8) 1 false)
  compare : CorrectAt w 8 (.addSubShift .W64 .SUBS .xzr (.gpr 9) (.gpr 4) .LSL 0)
  stop : CorrectAt w 9 (.bCond .EQ 16)
  limit : CorrectAt w 10 (.addSubShift .W32 .SUBS .xzr (.gpr 8) (.gpr 1) .LSL 0)
  back : CorrectAt w 11 (.bCond .CC (-20))
  clear : CorrectAt w 12 (.moveWide .W32 .MOVZ (.gpr 8) 0 0)

def size (s : K) := (s.w 1).toNat
def slot (s : K) (i : Nat) := s.x 0 + uv (8*i)
def tag (s : K) (i : Nat) := s.mem.read64 (slot s i)
def matchId (s : K) (i : Nat) := tag s i == s.x 4

def Readable (s : K) := valid s → ∀ i, i < size s → s.mem.canRead (slot s i) 8

structure Access (s : K) : Prop where
  reply : s.mem.canWrite (s.x 5) 8
  read : Readable s

-- Only x8, x9 and flags may differ at each cut.
def carry (s : K) (i : Nat) (x : U) (f : PState) :=
  { (s.set 9 x).set 8 (uv i) with flags := f }

def Done (s : K) (v : Nat) (t : K) :=
  ∃ x f, t = ReaderISA.exitState (carry s v x f)

def loop (w : List I) (s : K) (post : Nat → K → Prop) : Loop Nat Nat :=
  ⟨w, seek (size s) (matchId s),fun i => size s-i,fun _ => 6,
   fun i t => i < size s ∧ ∃ x f, t = carry s i x f,fun _ => post⟩

theorem atIndex (i : Nat) (small : i < 2^32) :
    narrow (uv i) = uv i ∧ (low (uv i)).toNat = i := by
  have wide : i < 2^64 := by omega
  constructor
  · apply BitVec.eq_of_toNat_eq
    simp [narrow,widen,low,uv,Nat.mod_eq_of_lt small,Nat.mod_eq_of_lt wide]
  simp [low,uv,Nat.mod_eq_of_lt small]

theorem indexShift (i : Nat) (small : i < 2^32) : narrow (uv i) <<< 3 = uv (8*i) := by
  rw [(atIndex i small).1,BitVec.shiftLeft_eq_mul_twoPow, Nat.mul_comm]
  rw [uv,uv,BitVec.ofNat_mul]
  rfl

theorem increment (i : Nat) (small : i+1 < 2^32) :
    widen (low (uv i) + 1) = uv (i+1) := by
  rw [←(atIndex (i+1) small).1]
  simp only [narrow,uv,BitVec.ofNat_add,low,BitVec.truncate,BitVec.setWidth_add _ _ (by decide : 32 ≤ 64)]
  rfl

variable {w : List I} {s : K}

theorem fetch (g : Body w) (acc : Readable s) (ok : valid s)
    (i : Nat) (inside : i < size s) (x : U) (f : PState) :
    Leg w 6 (carry s i x f) (some 8) (carry s (i+1) (tag s i) f) := by
  have small : i+1 < 2^32 := Nat.lt_of_le_of_lt inside (s.w 1).isLt
  let a := carry s i x f
  let b := a.set 9 (tag s i)
  have load : Leg w 6 a (some 7) b := by
    apply along g.fetch
    intro q pc
    let addr := s.x 0 + (narrow (uv i) <<< 3)
    change (if !s.mem.canRead addr 8 then _
      else (a.set 9 (s.mem.read64 addr)).place q (pc+4)) = _
    have eq : addr = slot s i := by unfold addr slot; rw [indexShift i (by omega)]
    rw [eq,acc ok i inside]
    rfl
  have plus : Leg w 7 b (some 8) (b.set 8 (uv (i+1))) := by
    apply along g.inc
    refine result (narrow (widen (AddWithCarry32 (low (narrow (uv i))) 1 false).1))
      (fun _ _ => rfl) ?_
    simp only [add32,narrow,lowWiden,increment i small]
    exact (atIndex (i+1) small).1
  have eq : b.set 8 (uv (i+1)) = carry s (i+1) (tag s i) f := by
    simp only [b,a,carry,K.set,RegFile.write,K.mk.injEq,RegFile.mk.injEq,and_true]
    funext r
    by_cases h : r = 8 <;> by_cases j : r = 9 <;> simp only [h,j,ite_true,ite_false]
  rw [eq] at plus
  exact load.next plus

theorem compareTag (g : Body w) (i : Nat) (f : PState) :
    ∃ h, Leg w 8 (carry s (i+1) (tag s i) f) (some (if matchId s i then 13 else 10))
      (carry s (i+1) (tag s i) h) := by
  let a := carry s (i+1) (tag s i) f
  let h := (AddWithCarry64 (tag s i) (~~~(s.x 4)) true).2
  let b := carry s (i+1) (tag s i) h
  have cmp : Leg w 8 a (some 9) b := by
    apply along g.compare
    intro q pc
    change K.place {a with flags := (AddWithCarry64 (tag s i) (~~~(s.x 4 <<< 0)) true).2}
      q (pc+4) = _
    rw [BitVec.shiftLeft_zero]; rfl
  have eq : b.flags.z = matchId s i := by
    change ((AddWithCarry64 (tag s i) (~~~(s.x 4)) true).1 == 0#64) = _
    rw [sub64]
    apply Bool.eq_iff_iff.mpr
    rw [matchId,beq_iff_eq,beq_iff_eq]
    constructor
    · intro z
      have e := BitVec.sub_add_cancel (tag s i) (s.x 4)
      rw [z,BitVec.zero_add] at e
      exact e.symm
    intro yes
    rw [yes,BitVec.sub_self]
  have stop := branch (s := b) (j:=13) _ b.flags.z g.stop rfl (fun _ _ => rfl)
  rw [eq] at stop
  exact ⟨h,cmp.next stop⟩

theorem compareCount (g : Body w) (i : Nat) (small : i < 2^32) (x : U) (f : PState) :
    ∃ h, Leg w 10 (carry s i x f) (some (if i < size s then 6 else 12)) (carry s i x h) := by
  let a := carry s i x f
  let b := a.compare (low (uv i)) (s.w 1)
  have limit : Leg w 10 a (some 11) b := by
    apply along g.limit
    refine flags (diff (low (narrow (uv i))) (low (widen (low (narrow (s.x 1)) <<< 0))))
      (fun _ _ => rfl) ?_
    simp only [narrow,lowWiden,BitVec.shiftLeft_zero]
    rfl
  have back := branch (s := b) (j:=6) _ (!b.flags.c) g.back rfl (fun _ _ => rfl)
  have c : b.flags.c = decide (size s ≤ (low (uv i)).toNat) := diffC _ _
  rw [c,(atIndex i small).2] at back
  simp only [Bool.not_eq_true',decide_eq_false_iff_not,Nat.not_le] at back
  exact ⟨b.flags,limit.next back⟩

theorem cleared (g : Body w) (i : Nat) (x : U) (f : PState) :
    Leg w 12 (carry s i x f) (some 13) (carry s 0 x f) := by
  have eq : (carry s i x f).set 8 0 = carry s 0 x f := by
    simp only [carry,K.set,RegFile.write,K.mk.injEq,RegFile.mk.injEq,and_true]
    funext r
    by_cases h : r = 8 <;> simp only [h,ite_true,ite_false] <;> rfl
  rw [←eq]
  exact along g.clear (fun _ _ => rfl)

-- @ref LLP 0049.017.014#register-returns — expose the live cursor
-- to any checked continuation. The loop itself needs no output cell.
def Continues (w : List I) (s : K) (post : Nat → K → Prop) :=
  ∀ v, v ≤ size s → ∀ x f, ∃ t, Leg w 13 (carry s v x f) none t ∧ post v t

theorem checks (g : Body w) (acc : Readable s) (ok : valid s)
    (post : Nat → K → Prop) (tail : Continues w s post) : (loop w s post).Checks := by
  intro i t h
  obtain ⟨inside,x,f,rfl⟩ := h
  have small : i+1 < 2^32 := Nat.lt_of_le_of_lt inside (s.w 1).isLt
  have load := fetch g acc ok i inside x f
  obtain ⟨h,firstBranch⟩ := compareTag (s:=s) g i f
  change (loop w s post).atStep i _ (seek (size s) (matchId s) i)
  rw [seek]
  by_cases hit : matchId s i
  · rw [ite_eq_left hit] at firstBranch ⊢
    obtain ⟨t,exit,claim⟩ := tail (i+1) inside (tag s i) h
    exact ⟨t,load.next (firstBranch.next exit),claim⟩
  rw [ite_eq_right hit] at firstBranch ⊢
  have before := load.next firstBranch
  obtain ⟨l,lastBranch⟩ := compareCount (s:=s) g (i+1) small (tag s i) h
  by_cases more : i+1 < size s
  · rw [ite_eq_left more] at lastBranch ⊢
    exact ⟨show size s - (i+1) < size s-i by omega,fun _ _ p => p,_,
      before.next lastBranch,Stable.refl _,more,tag s i,l,rfl⟩
  rw [ite_eq_right more] at lastBranch ⊢
  have no := cleared (s:=s) g (i+1) (tag s i) l
  obtain ⟨t,exit,claim⟩ := tail 0 (Nat.zero_le _) (tag s i) l
  exact ⟨t,before.next (lastBranch.next (no.next exit)),claim⟩

def Result (s : K) (v : Nat) :=
  if valid s then First (size s) (matchId s) 0 v else v = 0

def Scans (w : List I) :=
  ∀ s, Access s → ∃ v t, Leg w 0 s none t ∧ Done s v t ∧ Result s v

theorem scanInto (a : Entry w) (g : Body w) (acc : Readable s)
    (post : Nat → K → Prop) (tail : Continues w s post) :
    ∃ v t, Leg w 0 s none t ∧ post v t ∧ Result s v := by
  obtain ⟨f,start⟩ := entry a s
  have eq : {s.set 8 0 with flags := f} = carry s 0 (s.x 9) f := by
    simp only [carry,K.x,K.set,RegFile.write,RegFile.read,K.mk.injEq,RegFile.mk.injEq,and_true]
    funext r
    by_cases h : r = 9
    · subst r; rfl
    simp only [ite_eq_right h]; rfl
  rw [eq] at start
  by_cases ok : valid s
  · rw [ite_eq_left ok] at start
    have pos : 0 < size s := by
      have nz := ok.2.2.2
      exact Nat.pos_of_ne_zero (fun h => nz (BitVec.eq_of_toNat_eq h))
    obtain ⟨t,rest,claim⟩ := (loop w s post).run (checks g acc ok post tail) 0 _ ⟨pos,s.x 9,f,rfl⟩
      0 (size s) (Nat.le_refl _)
    exact ⟨_,t,start.next rest,claim,by rw [Result,ite_eq_left ok]; exact first _ _ _ pos (by omega) _⟩
  rw [ite_eq_right ok] at start
  obtain ⟨t,exit,claim⟩ := tail 0 (Nat.zero_le _) (s.x 9) f
  exact ⟨0,t,start.next exit,claim,by rw [Result,ite_eq_right ok]⟩

theorem scans (a : Entry w) (g : Body w) (tail : ReaderISA.Reply w 13) : Scans w := by
  intro s acc
  apply scanInto a g acc.read (Done s)
  intro v _ x f
  exact ⟨_,ReaderISA.reply tail _ acc.reply,x,f,rfl⟩

#print axioms scans
end FindRow
