-- @ref LLP 0049.019.004#carry-a-proof-across-schedules
import Rank
-- @ref LLP 0049.019.005#endpoints-and-a-concrete-execution
import Live
import ClearSource
namespace Willow
open ArmBlock ArmBlock.Path Laser.Portable Laser.Dispatch
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000

-- The file has no schedule parameters. Unique register and label
-- candidates come from the inspected frame and decoded control flow.
-- The entry and iteration proofs must establish their proposed roles.
def loopPC := exactlyOne (backwardTests words)
def retPC := exactlyOne (returns words)
def resultReg := exactlyOne (gpr.filter (· > 1))
def fillReg := exactlyOne simd
def bytes := words.length * 4

def Ready (e : Env) (s : State) := s.result = none ∧ s.r 2 = e.output
def Live (e : Env) (s : State) (p n : Nat) :=
  Ready e s ∧ s.r 0 = p ∧ W (s.r 1) = n ∧ W (s.r resultReg) = 0 ∧
    s.v fillReg = ⟨0,0,0,0⟩

def entryPost (e : Env) (p n : Nat) : Post
  | .cut k, t, w => k = loopPC ∧ valid n ∧ Live e t p n ∧ w = []
  | .ret k, t, w => k = retPC ∧ ¬valid n ∧ t.r 0 = 0 ∧
      t.result = some 4294967295 ∧ w = []

theorem startMachine (e s p n) (ready : Ready e s) (base : s.r 0 = p)
    (count : W (s.r 1) = n) (fits : e.output+4 ≤ 18446744073709551616) :
    Reaches words [loopPC] e 0 s (entryPost e p n) := by
  obtain ⟨empty,out⟩ := ready
  have fit : X e.output = e.output := Nat.mod_eq_of_lt (by omega)
  have range : W n = n := by rw [← count,word32]
  have mask : n &&& 31 = n%32 := Nat.and_two_pow_sub_one_eq_mod n 5
  have low : W (n%32) = n%32 := Nat.mod_eq_of_lt (by omega)
  linked_path
  conv in loopPC => cbv
  by_cases nz : n = 0 <;> by_cases big : n > 65536 <;> by_cases div : n%32 = 0
  all_goals try omega
  all_goals run_path
  all_goals simp only [entryPost,Live,Ready,valid]
  all_goals try (conv in (occs := *) retPC => cbv)
  all_goals try (conv in loopPC => cbv)
  all_goals run_path
  simp [resultReg,fillReg,exactlyOne,gpr,simd]
  omega


-- A proposed iteration width. It must divide the public granularity,
-- and the proof below has to recover that exact update and write count.
def width := exactlyOne ((decodeAll words).filterMap fun op => match op with
  | some (.act (.subs32 1 1 n)) => some n
  | _ => none)
theorem size : width > 0 ∧ 32%width = 0 := by decide +kernel

def again (e : Env) (p n : Nat) : Post
  | .cut k, t, w => k = loopPC ∧ n ≠ 0 ∧ Ready e t ∧ t.r 0 = p+4*width ∧
    W (t.r 1) = n ∧ W (t.r resultReg) = 0 ∧ w = cells p 0 width
  | .ret k, t, w => k = retPC ∧ n = 0 ∧ t.r 0 = 0 ∧ t.result = some 0 ∧ w = cells p 0 width

theorem subCount (n k : Nat) (small : n+k ≤ 65536) :
    subWord (n+k) k = n := by
  unfold subWord
  have h : n+k+4294967296-k = n+4294967296 := by omega
  rw [h,W,Nat.add_mod_right]
  exact Nat.mod_eq_of_lt (by omega)

theorem iteration (e s p n)
    (live : Live e s p (n+width)) (fits : e.output+4 ≤ 18446744073709551616)
    (align : p%4 = 0) (extent : p+4*(n+width) ≤ 18446744073709551616)
    (small : n+width ≤ 65536) :
    Loop.Segment words [loopPC] e loopPC s (again e p n) := by
  have low : W n = n := Nat.mod_eq_of_lt (by omega)
  have diff := subCount n width small
  conv at diff in (occs := *) width => cbv
  conv at live in (occs := *) width => cbv
  conv at small in (occs := *) width => cbv
  conv at extent in (occs := *) width => cbv
  simp only [Live,Ready,resultReg,fillReg,exactlyOne,gpr,simd] at live
  simp at live
  obtain ⟨⟨empty,out⟩,base,count,z,v⟩ := live
  have fit : X e.output = e.output := Nat.mod_eq_of_lt (by omega)
  have addr (x : Nat) (b : x < 18446744073709551616) : X x = x := Nat.mod_eq_of_lt b
  refine ⟨words.length,?_⟩
  conv in decodeAll _ => cbv
  conv in List.length _ => cbv
  conv in (occs := *) loopPC => cbv
  by_cases nz : n = 0
  case' pos => rw [nz] at diff count
  all_goals run_path
  all_goals simp only [again,Ready]
  all_goals conv in (occs := *) width => cbv
  all_goals try simp (disch := omega) only [rewind]
  all_goals try simp (disch := omega) [addr]
  · conv in retPC => cbv
    repeat' first | apply And.intro | rfl | omega
  · conv in loopPC => cbv
    simp [resultReg,exactlyOne,gpr,out,z,nz]
    repeat' first | apply And.intro | rfl | omega

def frame : Frame := ⟨gpr.contains,simd.contains,nzcv⟩
theorem layout : frame.check words = true ∧ fetch words retPC = some .ret := by decide +kernel

-- @ref LLP 0049.017.010.003#a-ranked-rule-at-loop-headers
def remaining : Loop (Nat × Nat) where
  headers := [loopPC]
  exits := []
  pc := fun _ => loopPC
  rank := Prod.snd
  live := fun (p,n) e s => Live e s p n ∧ n ≠ 0 ∧ width ∣ n ∧
    e.output+4 ≤ 18446744073709551616 ∧ p%4 = 0 ∧
    p+4*n ≤ 18446744073709551616 ∧ n ≤ 65536
  goal := fun (p,n) _ exit t w => exit = .ret retPC ∧ w = cells p 0 n ∧
    t.r 0 = 0 ∧ t.result = some 0

theorem closed : remaining.Closed words := by
  rintro ⟨p,n⟩ e s ⟨live,nz,div,fits,align,extent,small⟩
  have pos := size.1
  have le := Nat.le_of_dvd (Nat.pos_of_ne_zero nz) div
  obtain ⟨m,rfl⟩ : ∃ m, n = m+width := ⟨n-width,by omega⟩
  refine ⟨by simp [remaining],_,iteration e s p m live fits align extent small,?_⟩
  rintro (k|k) t w h r
  · obtain ⟨rfl,more,ready,base,count,zero,rfl⟩ := h
    -- The fill vector comes from its producer and the checked frame.
    have keep : ArmBlock.Live.check words (ArmBlock.Live.interval loopPC words.length)
        ⟨fun _ => true,fun j => j != fillReg,true⟩ = true := by decide +kernel
    change Edit.Runs words e loopPC s _ _ t at r
    have retained := (ArmBlock.Live.through keep r).2 (by decide +kernel) (by decide +kernel)
    have state : Live e t (p+4*width) m :=
      ⟨ready,base,count,zero,(retained.2.1 fillReg (by simp)).trans live.2.2.2.2⟩
    have dvd := (Nat.dvd_add_iff_left (Nat.dvd_refl width)).mpr div
    simp only [Loop.nextGoal,remaining,List.mem_singleton,ite_true]
    refine ⟨(p+4*width,m),trivial,by omega,⟨state,more,dvd,fits,by omega,by omega,by omega⟩,?_⟩
    rintro last u v ⟨stop,rfl,a,b⟩
    exact ⟨stop,by rw [cells_join,Nat.add_comm width],a,b⟩
  · obtain ⟨rfl,rfl,a,b,rfl⟩ := h
    exact ⟨rfl,by simp,a,b⟩

theorem drain (n p e s) (live : Live e s p n) (nz : n ≠ 0) (div : width ∣ n)
    (fits : e.output+4 ≤ 18446744073709551616)
    (align : p%4 = 0) (extent : p+4*n ≤ 18446744073709551616) (small : n ≤ 65536) :
    ∃ t, Edit.Runs words e loopPC s (cells p 0 n) retPC t ∧ t.r 0 = 0 ∧ t.result = some 0 := by
  obtain ⟨exit,t,w,_,run,rfl,rfl,a,b⟩ := remaining.run closed (x:=(p,n)) (e:=e) (s:=s)
    ⟨live,nz,div,fits,align,extent,small⟩
  exact ⟨t,run,a,b⟩

-- The caller supplies an exclusive writable history loan and a distinct
-- live ABI slot in normal memory. Rejection needs no history access.
structure Placed (e : Env) (s : State) : Prop where
  empty : s.result = none
  slot : s.r 2 = e.output
  fits : e.output+4 ≤ 18446744073709551616
  image : e.origin%32 = 0 ∧ e.origin+bytes ≤ 18446744073709551616
  result : e.output%4 = 0
  apart : e.output+4 ≤ e.origin ∨ e.origin+bytes ≤ e.output
  storage : valid (s.low 1) →
    s.r 0%4 = 0 ∧ s.r 0+4*s.low 1 ≤ 18446744073709551616 ∧
    (s.r 0+4*s.low 1 ≤ e.origin ∨ e.origin+bytes ≤ s.r 0) ∧
    (s.r 0+4*s.low 1 ≤ e.output ∨ e.output+4 ≤ s.r 0)

def post (e : Env) (p n q : Nat) :=
  if valid n ∧ p ≤ q ∧ q < p+4*n ∧ q%4 = 0 then some 0 else e.read q

theorem safeSlot {e s} (h : Placed e s) : Edit.Slot e (writes (s.r 0) (s.low 1)) := by
  refine ⟨h.result,h.fits,?_⟩
  intro p v mem
  unfold writes at mem
  split at mem
  · rename_i ok
    have other := (h.storage ok).2.2.2
    have := Edit.within mem
    omega
  · contradiction

theorem machine (e s) (h : Placed e s) :
    ∃ t, Edit.Runs words e 0 s (writes (s.r 0) (s.low 1)) retPC t ∧
      t.r 0 = 0 ∧ t.result = some (output (s.low 1)) := by
  obtain ⟨exit,t,w,_,r,a⟩ :=
    startMachine e s (s.r 0) (s.low 1) ⟨h.empty,h.slot⟩ rfl rfl h.fits
  cases exit with
  | ret k =>
    obtain ⟨rfl,no,status,res,rfl⟩ := a
    rw [writes,output,ite_eq_right no,ite_eq_right no]
    exact ⟨t,r,status,res⟩
  | cut k =>
    obtain ⟨rfl,ok,live,rfl⟩ := a
    rw [writes,output,ite_eq_left ok,ite_eq_left ok]
    have div := Nat.dvd_trans (Nat.dvd_of_mod_eq_zero size.2) (Nat.dvd_of_mod_eq_zero ok.2.2)
    have region := h.storage ok
    obtain ⟨u,run,status,res⟩ := drain _ _ _ _ live ok.1 div h.fits region.1 region.2.1 ok.2.1
    exact ⟨u,r.thenRun run,status,res⟩

theorem clear (e s) (h : Placed e s) :
    Edit.Agrees e s retPC (allowance (s.low 1)) (writes (s.r 0) (s.low 1)) (output (s.low 1)) ∧
    (∀ q, (Edit.replay e (writes (s.r 0) (s.low 1))).read q = post e (s.r 0) (s.low 1) q) ∧
    (∀ q, (e.origin ≤ q ∧ q < e.origin+bytes) ∨ q = e.output →
      post e (s.r 0) (s.low 1) q = e.read q) := by
  refine ⟨Edit.connect (safeSlot h) signature.2.2 h.empty h.slot layout.1 layout.2
    (portable e.read s.r rfl rfl)
    (machine e s h),
    ?_,?_⟩
  · intro q
    by_cases ok : valid (s.low 1)
    · simp only [writes,ok,ite_true,post,true_and]
      exact Edit.footprint _ _ _ _ _ (h.storage ok).1
    · simp [writes,post,ok,Edit.replay,applyWrites]
  · intro q other
    unfold post
    split
    · rename_i inside
      have disjoint := (h.storage inside.1).2.2
      omega
    · rfl
#print axioms clear
end Willow
