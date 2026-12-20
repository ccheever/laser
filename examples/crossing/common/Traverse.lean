-- @ref LLP 0049.017.014#chunk-contracts
import Glide

namespace Traverse
open Route Wide Masks Chunks Glide ByteLeaf ScanLaw

-- Leave the next instruction unexecuted. O5 can switch to a 64-byte
-- schedule or re-read bytes in the suffix, outside this observation.
def End (p : Text) (k : Mode) (a : Word) (xs : List UInt8) (m : Journal.Memory)
    (y : Cut) (pre rest : List UInt8) :=
  xs = pre ++ rest ∧ Stable k a pre rest y.s.r y.b ∧ pre.length % 16 = 0 ∧
  (((k = .delegate → 80 ≤ xs.length → pre.length = 0) ∧ y.pc = loc p (hit k) ∧ 16 ≤ rest.length ∧ ¬Good k (rest.take 16) ∧
    y.s.r (out k) = result k (load m (a+idx pre.length)) ∧ y.s.r (out k) ≠ 0 ∧
    (k = .mixed → y.b.q 0 = load m (a+idx pre.length)) ∧
    y.b.log = visits a (pre++rest.take 16) []) ∨
   (16 ≤ pre.length ∧ (k = .delegate → 80 ≤ xs.length → pre.length = 16) ∧
    y.b.log = visits a pre [] ∧
     ((y.pc = loc p (tail k) ∧ rest.length < 16) ∨
      (k = .delegate ∧ y.pc = loc p 28 ∧ 64 ≤ rest.length))))

def Done (p : Text) (k : Mode) (a : Word) (xs : List UInt8) (m : Journal.Memory)
    (runResult : Option Cut) :=
  ∃ y pre rest, runResult = some y ∧ End p k a xs m y pre rest

def fuel (k : Mode) (n : Nat) := 1+n*(period k+9)

theorem advance {p k} (code : Linked k p) (m : Journal.Memory) {a xs pre rest}
    (input : xs = pre ++ rest) (size : xs.length < 2^31)
    (multiple : pre.length % 16 = 0) (moved16 : 16 ≤ pre.length)
    (first : k = .delegate → 80 ≤ xs.length → pre.length = 16)
    {s b} (inv : Inv k a pre rest (plus k s) (Chunks.merge k b)) (n : Nat)
    (back : (k = .delegate → rest.length < 64) → 16 ≤ rest.length → Done p k a xs m
      (run p k m (head k) (fuel k n) (plus k s) (Chunks.merge k b))) :
    Done p k a xs m (run p k m (head k+9) (fuel k n+period k) s b) := by
  have total : pre.length + rest.length < 2^31 := by simpa [input] using size
  have small := short inv total moved16
  have count : fuel k n = n*(period k+9)+1 := Nat.add_comm _ _
  rw [count,code.advance]
  rw [count] at back
  cases k
  · dsimp only
    split
    · next h =>
      exact ⟨_,pre,rest,rfl,input,inv.toStable,multiple,
        .inr ⟨moved16,first,inv.reads,.inl ⟨rfl,small.mp h⟩⟩⟩
    · next h => exact back (by simp) (Nat.le_of_not_lt (mt small.mpr h))
  · dsimp only
    split
    · next below =>
      split
      · next h =>
        exact ⟨_,pre,rest,rfl,input,inv.toStable,multiple,
          .inr ⟨moved16,first,inv.reads,.inl ⟨rfl,small.mp h⟩⟩⟩
      · next h => exact back (fun _ => (smallBatch inv total).mp below) (Nat.le_of_not_lt (mt small.mpr h))
    · next h =>
      exact ⟨_,pre,rest,rfl,input,inv.toStable,multiple,
        .inr ⟨moved16,first,inv.reads,.inr ⟨rfl,rfl,Nat.le_of_not_lt (mt (smallBatch inv total).mpr h)⟩⟩⟩

theorem granted {p k} (code : Linked k p) (m : Journal.Memory) (s : State) (b : Bank)
    (n : Nat) (ok : b.permits (pointer k s) 16 = true) :
    run p k m (head k) (n+8) s b =
      run p k m (head k+8) n (moved k s (body k m s b)) (body k m s b) := by
  have read (t : Nat) : run p k m (head k) (t+1) s b =
      run p k m (head k+1) t s (fetchQ m b 0 (pointer k s)) := by
    rw [code.read,ite_eq_left ok];rfl
  rw [read,code.prepare];rfl

theorem loop {p k} (code : Linked k p) (m : Journal.Memory) {a xs pre rest}
    (input : xs = pre ++ rest) (size : xs.length < 2^31)
    (range : a.toNat + xs.length < 2^64)
    (early : k = .delegate → 80 ≤ xs.length → pre.length = 0)
    (multiple : pre.length % 16 = 0) (full : 16 ≤ rest.length)
    {s b} (inv : Inv k a pre rest s b) (view : View (ByteView.read m) (a+idx pre.length) rest)
    (n : Nat) (budget : rest.length / 16 ≤ n) :
    Done p k a xs m (run p k m (head k) (fuel k n) s b) := by
  induction n generalizing pre rest s b with
  | zero => omega
  | succ n ih =>
    have ticks : fuel k (n+1) = n*(period k+9)+period k+1+1+8 := by
      rw [fuel,Nat.succ_mul];omega
    have guard := permitted inv (by simpa [input] using range) full
    rw [ticks,granted code _ _ _ _ guard,code.test]
    let t := body k m s b
    let u := moved k s t
    change Done _ _ _ _ _ (if (u.r (out k) == 0) != true then some ⟨loc p (hit k),u,t⟩
      else run p k m (head k+9) (n*(period k+9)+period k+1) u t)
    obtain ⟨st,reads,eq,pass,lanes⟩ := probe inv view full
    by_cases good : Good k (rest.take 16)
    · have z : u.r (out k) = 0 := pass.mpr good
      rw [ite_eq_right (by simp [z])]
      have total : pre.length + rest.length < 2^31 := by simpa [input] using size
      have next := step st reads (fun h => (congrArg List.ofFn (lanes h)).trans
        (Window.window view full)) good total full
      have ct : (pre++rest.take 16).length = pre.length + 16 := by
        simp [Nat.min_eq_left full]
      have same : xs = pre ++ rest.take 16 ++ rest.drop 16 := by
        rw [List.append_assoc,List.take_append_drop,input]
      rw [show n*(period k+9)+period k+1 = fuel k n+period k by unfold fuel;omega]
      have first : k = .delegate → 80 ≤ xs.length → (pre++rest.take 16).length = 16 := by
        intro mode long
        rw [ct,early mode long]
      apply advance code m same size (by omega) (by omega) first next
      intro below big
      have restart : k = .delegate → 80 ≤ xs.length → (pre++rest.take 16).length = 0 := by
        intro mode long
        have total' := congrArg List.length same
        rw [List.length_append,first mode long] at total'
        have := below mode
        omega
      apply ih same restart (by omega) big next
      · rw [ct,←Window.shift]
        exact Window.suffixView view _
      · rw [List.length_drop];omega
    · have ne : u.r (out k) ≠ 0 := mt pass.mp good
      rw [ite_eq_left (by simp;exact ne)]
      exact ⟨_,pre,rest,rfl,input,st,multiple,.inl ⟨early,rfl,full,good,eq,ne,lanes,reads⟩⟩

theorem consequences {p k a xs m y pre rest} (h : End p k a xs m y pre rest)
    (range : a.toNat + xs.length < 2^64) :
    Prefix.scan xs = Prefix.cat (Prefix.scan pre) (Prefix.scan rest) ∧
    (Prefix.scan pre).count = pre.length ∧
    ((Prefix.scan pre).ascii = true ↔ k = .delegate ∨ Clean (y.b.q 19)) ∧
    Window.Licensed a xs 15 y.b.log := by
  obtain ⟨rfl,st,_,why⟩ := h
  obtain ⟨full,clean⟩ := (pass k pre).mp st.passed
  have join : Prefix.scan (pre ++ rest) = Prefix.cat (Prefix.scan pre) (Prefix.scan rest) := by
    rw [Prefix.splitAt,ite_eq_right (by omega)]
  refine ⟨join,full,?_,range,?_⟩
  · cases k
    · simpa only [Masks.ascii full,show Mode.mixed ≠ Mode.delegate by decide,false_or] using (st.summary rfl).symm
    · exact iff_of_true (clean rfl) (.inl rfl)
  have size : (inspected (pre++rest)).length =
      min (pre.length + (Prefix.scan rest).count + 1) (pre.length+rest.length) := by
    simp only [inspected,List.length_take,join,Prefix.cat,full,List.length_append]
  rw [List.length_append,size]
  rcases why with ⟨_,_,big,_,_,_,_,reads⟩ | ⟨_,_,reads,_⟩
  · refine ⟨pre.length+16,by omega,by omega,?_⟩
    rw [List.take_append,List.take_of_length_le (by omega : pre.length ≤ pre.length + 16),
      Nat.add_sub_cancel_left,reads]
  · exact ⟨pre.length,by omega,by omega,by simp [reads]⟩

def Verified (k : Mode) (p : Text) :=
  ∀ (m : Journal.Memory) (s : State) (q : Nat → Q) (xs : List UInt8),
    View (ByteView.read m) (s.r 0) xs → len k s = idx xs.length →
    16 ≤ xs.length → xs.length < 2^31 → (s.r 0).toNat + xs.length < 2^64 →
    ∃ y pre rest,
      run p k m 0 (fuel k (xs.length/16)+head k) s ⟨q,[],within (s.r 0) xs.length⟩ = some y ∧
      End p k (s.r 0) xs m y pre rest ∧
      Prefix.scan xs = Prefix.cat (Prefix.scan pre) (Prefix.scan rest) ∧
      (Prefix.scan pre).count = pre.length ∧
      ((Prefix.scan pre).ascii = true ↔ k = .delegate ∨ Clean (y.b.q 19)) ∧
      Window.Licensed (s.r 0) xs 15 y.b.log

theorem verify {p k} (code : Linked k p) : Verified k p := by
  intro m s q xs view length big size range
  have lo : ¬len k s < 16 := by
    rw [length,BitVec.lt_def,small (by omega)]
    exact Nat.not_lt_of_ge big
  have active : Done p k (s.r 0) xs m
      (run p k m (head k) (fuel k (xs.length/16)) (start k s) (ready k ⟨q,[],within (s.r 0) xs.length⟩)) :=
    loop code m (List.nil_append xs).symm size range (by simp) rfl big (enter length big size)
      (by simpa [idx] using view) _ (Nat.le_refl _)
  obtain ⟨y,pre,rest,runEq,h⟩ := active
  refine ⟨y,pre,rest,?_,h,consequences h range⟩
  rw [code.launch]
  cases k
  · have nz : len .mixed s ≠ 0 := by
      intro z;rw [z] at lo;exact lo (by decide)
    simp only [ite_eq_right lo,ite_eq_right (show ¬((len .mixed s == 0) != false) = true by
      simp;exact nz)]
    exact runEq
  · have over : ¬len .delegate s < 8 :=
      fun h => lo (BitVec.lt_trans h (by decide))
    simp only [ite_eq_right over,ite_eq_right lo]
    exact runEq

theorem denied {p k} (code : Linked k p) (m : Journal.Memory) (s : State) (b : Bank)
    (n : Nat) (no : b.permits (pointer k s) 16 = false) :
    run p k m (head k) (n+1) s b = none := by
  rw [code.read,ite_eq_right (by simp [no])]
  rfl

end Traverse
