-- @ref LLP 0049.017.014#register-returns
import CallSite
namespace Fused
open O2.ISA Arm64
set_option maxHeartbeats 3500000
set_option maxRecDepth 16000

local macro "word" : tactic => `(tactic| exact ⟨by decide,rfl,by intro h; cases h⟩)

theorem elsewhere (m : O2.ISA.Mem) (p a : U) (v : I) (h : ¬Within a 4 p) :
    (m.write32 a v).cells p = m.cells p := by
  have diff (i : Nat) (hi : i < 4) : p ≠ a + uv i := fun e => h ⟨i,hi,e⟩
  unfold AsmCore.Mem.write32
  rw [cell8 _ _ _ _ (diff 3 (by decide)),cell8 _ _ _ _ (diff 2 (by decide)),
      cell8 _ _ _ _ (diff 1 (by decide)),cell8 _ _ _ _ (diff 0 (by decide))]

theorem received (m : O2.ISA.Mem) (a : U) (v : I) : (m.write32 a v).read32 a = v := by
  simp only [AsmCore.Mem.write32, AsmCore.Mem.read32, read8Write, BitVec.add_right_inj]
  simp (config := { decide := true }) only [↓reduceIte]
  repeat rw [BitVec.extractLsb'_append_extractLsb'_eq_extractLsb' (by rfl)]
  simp

theorem stable32 (m : O2.ISA.Mem) (a : U) (v : I) (wr : m.canWrite a 4) :
    Stable m (m.write32 a v) := by
  refine ⟨fun p => by simp only [AsmCore.Mem.write32,perm8],?_⟩
  intro p hx
  apply elsewhere
  intro overlap
  have no := atPerm (test:=fun q => q.w && !q.x) (a:=a) (n:=4) wr p overlap
  rw [hx,Bool.not_true,Bool.and_false] at no
  contradiction

def encode : Option I → U
  | none => denied
  | some v => widen v

def delivered (s : K) : Option I → K
  | none => s.set 0 0
  | some v => {s.set 0 1 with mem := s.mem.write32 (s.x 15) v}

def back (s : K) := s.set 30 (s.x 16)
def Needed (s : K) (r : Option I) := ∀ v, r = some v → s.mem.canWrite (s.x 15) 4

theorem copy {s : K} {v : I} (value : s.x 0 = widen v) (wr : s.mem.canWrite (s.x 15) 4) :
    Leg bridge 20 s none (delivered s (some v)) := by
  let t := {s with mem := s.mem.write32 (s.x 15) v}
  have store : Leg bridge 20 s (some 21) t := by
    apply along (show CorrectAt bridge 20 (.str .W32 (.gpr 0) (.Offset (.gpr 15) 0)) by word)
    intro q pc
    change (if !s.mem.canWrite (s.x 15+0) 4 then _
      else K.place {s with mem := s.mem.write32 (s.x 15+0) (low (s.x 0))} q (pc+4)) = _
    rw [show s.x 15+0 = s.x 15 by exact BitVec.add_zero _,wr,value,lowWiden]
    rfl
  have ok : Leg bridge 21 t (some 22) (delivered s (some v)) :=
    along (show CorrectAt bridge 21 (.moveWide .W32 .MOVZ (.gpr 0) 1 0) by word)
      (fun _ _ => rfl)
  refine store.thenAt (ok.next ?_) (fun b h => (stable32 _ _ v wr).loaded b h)
  exact returning (show CorrectAt bridge 22 (.ret (.gpr 30)) by word) (fun _ _ => rfl)

theorem restore (s : K) : Leg bridge 18 s (some 19) (back s) := by
  apply along (show CorrectAt bridge 18 (.logicalShift .W64 .ORR (.gpr 30) .xzr
    (.gpr 16) .LSL 0) by word)
  refine result (0#64 ||| (s.x 16 <<< 0)) (fun _ _ => rfl) ?_
  simp only [BitVec.zero_or,BitVec.shiftLeft_zero]

theorem returned {s : K} {r : Option I} (v : s.x 0 = encode r) (wr : Needed s r) :
    Leg bridge 18 s none (delivered (back s) r) := by
  have test := branch (s:=back s) (j:=23) 16 ((s.x 0).getLsbD 32 == true)
    (show CorrectAt bridge 19 (.tbz .W64 true (.gpr 0) 32 16) by word) rfl (fun _ _ => rfl)
  rw [v] at test
  cases r with
  | none =>
    change Leg bridge 19 (back s) (some 23) (back s) at test
    have fail : Leg bridge 23 (back s) (some 24) (delivered (back s) none) :=
      along (show CorrectAt bridge 23 (.moveWide .W32 .MOVZ (.gpr 0) 0 0) by word)
        (fun _ _ => rfl)
    exact (restore s).next (test.next (fail.next
      (returning (show CorrectAt bridge 24 (.ret (.gpr 30)) by word) (fun _ _ => rfl))))
  | some x =>
    have clear : (encode (some x)).getLsbD 32 = false := by simp [encode,widen]
    rw [clear] at test
    exact (restore s).next (test.next (copy v (wr x rfl)))

-- Specify what the outer caller can observe, including the exact
-- memory update, the absence of any change elsewhere and preserved
-- registers. A refusal needs no writable output.
def Live (s t : K) := t.sp = s.sp ∧ t.x 30 = s.x 30 ∧
  ∀ r : R, 17 < r.toNat → t.x r = s.x r

def Effect (s t : K) (r : Option I) : Prop :=
  Live s t ∧ Stable s.mem t.mem ∧
  (∀ p, ¬Within (s.x 4) 4 p → t.mem.cells p = s.mem.cells p) ∧
  match r with
  | none => t.x 0 = 0 ∧ t.mem = s.mem
  | some v => t.x 0 = 1 ∧ t.mem = s.mem.write32 (s.x 4) v ∧ t.mem.read32 (s.x 4) = v

def Output (s : K) (r : Option I) := ∀ v, r = some v → s.mem.canWrite (s.x 4) 4

def Completes (s : K) (r : Option I) :=
  ∃ t, (∀ q prog, Path prog (s.place q (loc bridgePC 0)) (t.place q (s.x 30))) ∧
    Effect s t r

theorem stays (s : K) (i x : U) (f : PState) (r : Option I) :
    Live s (delivered (back ((cursor (arguments s) i x f).set 0 (encode r))) r) := by
  cases r <;> refine ⟨rfl,rfl,?_⟩ <;> intro j large
  all_goals
    by_cases link : j = 30
    · subst j; rfl
    have other (k : R) (small : k.toNat ≤ 17) : j ≠ k := by intro h; subst j; omega
    simp only [delivered,back,cursor,arguments,beforeCall,tables,saved,K.x,K.set,
      RegFile.read,RegFile.write,link,ite_false,
      other 0 (by decide),other 1 (by decide),other 2 (by decide),
      other 3 (by decide),other 4 (by decide),other 5 (by decide),
      other 6 (by decide),other 7 (by decide),other 8 (by decide),
      other 9 (by decide),other 10 (by decide),other 11 (by decide),
      other 12 (by decide),other 13 (by decide),other 14 (by decide),
      other 15 (by decide),other 16 (by decide)]

theorem completes {s : K} {r : Option I}
    (h : Header s) (views : Views (arguments s)) (wr : Output s r)
    (entryCode : Loaded bridge s.mem bridgePC) (readCode : Loaded reader s.mem readerPC)
    (meaning : ∀ v, FindRow.Result (arguments s) v → answer (arguments s) v = encode r) :
    Completes s r := by
  obtain ⟨v,t,scan,out,row⟩ := fused views
  rw [meaning v row] at out
  obtain ⟨i,x,f,rfl⟩ := out
  let a := (cursor (arguments s) i x f).set 0 (encode r)
  let z := delivered (back a) r
  have suffix : Leg bridge 18 a none z := returned (r:=r) rfl wr
  have live : Live s z := stays s i x f r
  refine ⟨z,?_,live,?_⟩
  · intro q prog
    have start := (call h entryCode q prog).join (scan q prog readerPC readCode)
    have rest := suffix q prog bridgePC entryCode
    change Path prog _ (z.place q (z.x 30)) at rest
    rw [live.2.1] at rest
    exact start.join rest
  cases r with
  | none => exact ⟨Stable.refl _,fun _ _ => rfl,rfl,rfl⟩
  | some v =>
    exact ⟨stable32 _ _ v (wr v rfl),fun p h => elsewhere _ p _ v h,rfl,rfl,received _ _ _⟩

#print axioms completes
end Fused
