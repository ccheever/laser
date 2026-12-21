-- @ref LLP 0049.017.014#chunk-contracts
import ReplyISA
namespace ReaderISA
open O2.ISA Arm64
set_option maxHeartbeats 1400000

-- Any implementation proving Executes may replace these particular
-- schedules. The caller never receives a Tests, Fetch or Reply.
def temp (s : K) (scratch : Bool) :=
  if scratch then s.set 9 (address s) else s
def Fetch (w : List I) (i j : Nat) (scratch : Bool) :=
  ∀ s : K, s.mem.canRead (address s) 4 →
    Leg w i s (some j) ((temp s scratch).set 8 (read s))

variable {w : List I} {i j : Nat} {scratch : Bool}

theorem direct (f : Indexed w i) : Fetch w i (i+1) false := indexed f
theorem expanded (f : Split w i) : Fetch w i (i+2) true := splitLoad f

theorem preserve (s : K) (x : U) (r : R) (h : r ≠ 8) : (s.set 8 x).x r = s.x r := by
  simp only [K.set,K.x,RegFile.read,RegFile.write,ite_eq_right h]

theorem finish {s t : K} (keep : Kept scratch s t) (sp : t.sp = s.sp)
    (m : t.mem = s.mem) (v : t.x 8 = value s) :
    EndState scratch s (exitState t) := by
  refine ⟨?_,sp,rfl,?_⟩
  · intro r a b c
    exact Eq.trans (show (exitState t).x r = t.x r by
      simp only [exitState,written,K.set,K.x,RegFile.read,RegFile.write,ite_eq_right a])
      (keep r a b c)
  change t.mem.write64 (t.x 5) (t.x 8) = _
  rw [m,keep 5 (by decide) (by decide) (Or.inl (by decide)),v]

theorem keptTemp (s : K) : Kept scratch s (temp s scratch) := by
  intro r _ _ c
  cases scratch
  · rfl
  have h := c.resolve_right (by decide)
  simp only [temp,ite_true,K.set,K.x,RegFile.read,RegFile.write,ite_eq_right h]

theorem loadedEnd {s t : K} (ok : pass s) (keep : Kept scratch s t)
    (sp : t.sp = s.sp) (m : t.mem = s.mem) (same : read t = read s) :
    EndState scratch s (exitState ((temp t scratch).set 8 (read t))) := by
  apply finish
  · intro r a b c
    exact (preserve _ _ _ b).trans ((keptTemp t r a b c).trans (keep r a b c))
  · cases scratch <;> exact sp
  · cases scratch <;> exact m
  change read t = value s
  rw [value,ite_eq_left ok,same]

theorem ready (s : K) (wr : s.mem.canWrite (s.x 5) 8) :
    ((temp s scratch).set 8 (read s)).mem.canWrite
      (((temp s scratch).set 8 (read s)).x 5) 8 := by
  cases scratch <;> exact wr

-- Distinct exits. The success block can choose its own scratch registers.
theorem forked (g : Tests w 0 j) (get : Fetch w 5 i scratch)
    (yes : Reply w i) (fallbackWord : Fallback w j) (no : Reply w (j+1)) :
    Executes w scratch := by
  intro s rights
  have first := check g s
  by_cases ok : pass s
  · rw [ite_eq_left ok] at first
    have f := get (tested s) (rights.2 ok)
    have endLeg := reply yes _ (ready (scratch := scratch) (tested s) rights.1)
    refine ⟨_,first.next (f.next endLeg (by cases scratch <;> rfl)),?_⟩
    exact loadedEnd ok (fun _ _ _ _ => rfl) rfl rfl rfl
  rw [ite_eq_right ok] at first
  have last := reply no ((tested s).set 8 miss) rights.1
  refine ⟨_,first.next ((fallback fallbackWord _).next last),?_⟩
  apply finish (s := s) (t := (tested s).set 8 miss) _ rfl rfl
  · change miss = value s
    rw [value,ite_eq_right ok]
  intro r _ h _
  exact preserve (tested s) miss r h

-- Shared return, refusal preloaded before any of the three guards.
theorem shared (f : Fallback w 0) (g : Tests w 1 i) (get : Fetch w 6 i scratch)
    (tail : Reply w i) : Executes w scratch := by
  intro s rights
  let pre := s.set 8 miss
  have first := fallback f s
  have guards := check g pre
  change Leg w 1 pre (some (if pass s then 6 else i)) (tested pre) at guards
  have keep : Kept scratch s (tested pre) := fun r _ h _ => preserve s miss r h
  by_cases ok : pass s
  · rw [ite_eq_left ok] at guards
    have load := get (tested pre) (rights.2 ok)
    have last := reply tail _ (ready (scratch := scratch) (tested pre) rights.1)
    refine ⟨_,first.next (guards.next (load.next last (by cases scratch <;> rfl))),?_⟩
    exact loadedEnd ok keep rfl rfl rfl
  rw [ite_eq_right ok] at guards
  refine ⟨_,first.next (guards.next (reply tail (tested pre) rights.1)),?_⟩
  apply finish keep rfl rfl
  change miss = value s
  rw [value,ite_eq_right ok]

end ReaderISA
