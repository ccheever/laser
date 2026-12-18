-- @ref LLP 0049.013#application-proof — use each actual generated caller.
import Schedule

namespace Laser.Machine.Caller.Pixels
set_option maxRecDepth 8192
set_option maxHeartbeats 1800000

def diff : List Word → List Word → Nat
  | a::as, b::bs => ones 64 (a ^^^ b) + diff as bs
  | _, _ => 0

def val (w x y z : Word) := count w + count x + (count y + count z)
def word (n : Nat) := BitVec.ofNat 64 n

theorem step (f : Nat) (w x y z a b c d e g h i j k l m n o p q : Word) :
    fn0_0 (applyBlock portable) f w x y z [a,b,c,d,e,g,h,i] [j,k,l,m,n,o,p,q] =
      some (push w (a ^^^ j) (e ^^^ n), push x (b ^^^ k) (g ^^^ o),
            push y (c ^^^ l) (h ^^^ p), push z (d ^^^ m) (i ^^^ q)) := by rfl

theorem finish (f : Nat) (w x y z : Word) :
    finishBlock (applyBlock portable) f w x y z = some (word (val w x y z)) := by
  unfold val word count
  simp only [BitVec.ofNat_add]
  rfl

theorem four (f : Nat) (a b c d e g h i : Word) :
    oneBlock (applyBlock portable) f [a,b,c,d] [e,g,h,i] =
    some (word (diff [a,b,c,d] [e,g,h,i])) := by
  have pair (x y : Word) :
      count (byteAdd (bytePop x) (bytePop y)) = ones 64 x + ones 64 y := by
    unfold count
    rw [(combine _ _ 8 8 (pop x).1 (pop y).1 (by decide)).2, (pop x).2, (pop y).2]
  change some (word (count (byteAdd (bytePop (a ^^^ e)) (bytePop (c ^^^ h)))) +
               word (count (byteAdd (bytePop (b ^^^ g)) (bytePop (d ^^^ i))))) = _
  simp only [pair, diff, word, ← BitVec.ofNat_add]
  apply congrArg some
  apply congrArg (BitVec.ofNat 64)
  omega

theorem split8 (xs : List Word) (ok : 8 ≤ xs.length) :
    ∃ a b c d e f g h rest, xs = a::b::c::d::e::f::g::h::rest := by
  cases xs
  · simp at ok
  iterate 7
    rename_i _tail
    cases _tail <;> simp only [List.length_cons, List.length_nil] at ok
    · omega
  exact ⟨_,_,_,_,_,_,_,_,_,rfl⟩

def reduced (xs ys : List Word) (f fuel : Nat) (w x y z : Word) (i : Nat) : Option Word := do
  let (a,b,c,d,_) ← iterate (fn0_3_turn0 (applyBlock portable) f xs ys xs.length)
    fuel (w,x,y,z,i)
  finishBlock (applyBlock portable) f a b c d

theorem inner (xs ys : List Word) (f : Nat) (small : xs.length < 2^32)
    (same : xs.length = ys.length) (fuel i : Nat) (w x y z : Word)
    (len : i ≤ xs.length) (aligned : (xs.length - i) % 8 = 0)
    (enough : (xs.length-i)/8 < fuel)
    (k : Nat) (hw : bounded w k) (hx : bounded x k) (hy : bounded y k) (hz : bounded z k)
    (safe : k + 2*(xs.length-i) < 256) :
    reduced xs ys f fuel w x y z i =
      some (word (val w x y z + diff (xs.drop i) (ys.drop i))) := by
  induction fuel generalizing i w x y z k with
  | zero => omega
  | succ fuel ih =>
    by_cases done : i = xs.length
    · simp [reduced, iterate, fn0_3_turn0, minus, done, finish, diff, same]
    have left : 8 ≤ (xs.drop i).length := by rw [List.length_drop]; omega
    have right : 8 ≤ (ys.drop i).length := by rw [List.length_drop]; omega
    obtain ⟨a,b,c,d,e,g,h,j,ls,L⟩ := split8 _ left
    obtain ⟨m,n,o,p,q,r,s,t,rs,R⟩ := split8 _ right
    have room : k + 16 < 256 := by omega
    obtain ⟨bw,ew⟩ := adds w (a ^^^ m) (e ^^^ q) k hw room
    obtain ⟨bx,ex⟩ := adds x (b ^^^ n) (g ^^^ r) k hx room
    obtain ⟨by',ey⟩ := adds y (c ^^^ o) (h ^^^ s) k hy room
    obtain ⟨bz,ez⟩ := adds z (d ^^^ p) (j ^^^ t) k hz room
    have next := ih (i+8) _ _ _ _ (by omega) (by omega) (by omega)
      (k+16) bw bx by' bz (by omega)
    rw [← List.drop_drop, ← List.drop_drop (l := ys), L, R] at next
    have go : fn0_3_turn0 (applyBlock portable) f xs ys xs.length (w,x,y,z,i) =
        some (some (push w (a ^^^ m) (e ^^^ q), push x (b ^^^ n) (g ^^^ r),
          push y (c ^^^ o) (h ^^^ s), push z (d ^^^ p) (j ^^^ t), i+8)) := by
      simp [fn0_3_turn0, minus, len, show xs.length - i ≥ 8 by omega, requireTrue,
        plus, show i+8 < 2^32 by omega, suffix, show i ≤ ys.length by omega,
        first, L, R, step]
    unfold reduced at next ⊢
    rw [iterate, go]
    refine next.trans ?_
    apply congrArg some
    apply congrArg word
    simp only [val, L, R, List.drop_succ_cons, List.drop_zero, diff, ew, ex, ey, ez]
    omega

theorem diff_cut (xs ys : List Word) (n : Nat) :
    diff xs ys = diff (xs.take n) (ys.take n) + diff (xs.drop n) (ys.drop n) := by
  induction n generalizing xs ys with
  | zero => simp [diff]
  | succ n ih =>
    cases xs <;> cases ys <;> simp [diff, Nat.add_assoc, ← ih]

theorem group (xs ys : List Word) (f : Nat) (same : xs.length = ys.length)
    (aligned : xs.length % 8 = 0) (short : xs.length ≤ 120) (enough : xs.length / 8 < f) :
    reduced xs ys f f 0 0 0 0 0 = some (word (diff xs ys)) := by
  have z : bounded 0 0 := by intro i _; simp [lane]
  have h := inner xs ys f (by omega) same f 0 0 0 0 0 (by omega) (by omega)
    (by omega) 0 z z z z (by omega)
  simpa only [show val 0 0 0 0 = 0 by rfl, Nat.zero_add, List.drop_zero] using h

theorem advance (xs ys : List Word) (f i : Nat) (a : Word) (small : xs.length < 2^32)
    (same : xs.length = ys.length) (more : i < xs.length)
    (aligned : (xs.length-i)%8 = 0) (enough : (xs.length-i)/8 < f) :
    let n := min (xs.length-i) 120
    turn f xs ys (state i a) =
      some (some (state (i+n) (a + word (diff ((xs.drop i).take n) ((ys.drop i).take n))))) := by
  let n := min (xs.length-i) 120
  have lx : ((xs.drop i).take n).length = n := by
    rw [List.length_take, List.length_drop]; unfold n; omega
  have ly : ((ys.drop i).take n).length = n := by
    rw [List.length_take, List.length_drop]; unfold n; omega
  have go := group ((xs.drop i).take n) ((ys.drop i).take n) f (by omega)
    (by rw [lx]; unfold n; omega) (by rw [lx]; unfold n; omega) (by rw [lx]; unfold n; omega)
  have ax : n ≤ (xs.drop i).length := by rw [List.length_drop]; unfold n; omega
  have ay : n ≤ (ys.drop i).length := by rw [List.length_drop]; unfold n; omega
  have endAt : (i+n)%2^32 = i+n := Nat.mod_eq_of_lt (by unfold n; omega)
  unfold reduced at go
  obtain ⟨⟨w,x,y,z,j⟩, it, result⟩ := Option.bind_eq_some_iff.mp go
  change finishBlock (applyBlock portable) f w x y z = _ at result
  unfold finishBlock at result
  simp only [turn, state, fn0_3_turn1, more, decide_true, ↓reduceIte, requireTrue, Nat.le_of_lt more,
    minus, pure, bind, Option.bind_some, suffix, show i ≤ ys.length by omega, first]
  change _ = some (some (state (i+n) (a + word (diff ((xs.drop i).take n) ((ys.drop i).take n)))))
  split
  · have sameN : 120 = n := by unfold n; simp_all only [decide_eq_true_eq]; omega
    rw [sameN]
    simp only [ax, ay, ↓reduceIte, it, result, Option.bind_some, endAt]
  · have sameN : xs.length - i = n := by unfold n; simp_all only [decide_eq_true_eq]; omega
    rw [sameN]
    simp only [ax, ay, ↓reduceIte, it, result, Option.bind_some, endAt]

theorem outer (xs ys : List Word) (f fuel i : Nat) (a : Word) (small : xs.length < 2^32)
    (same : xs.length = ys.length) (len : i ≤ xs.length)
    (aligned : (xs.length-i)%8 = 0) (enough : (xs.length-i)/8 < fuel) (bound : fuel ≤ f) :
    iterate (turn f xs ys) fuel (state i a) =
      some (state xs.length (a + word (diff (xs.drop i) (ys.drop i)))) := by
  induction fuel generalizing i a with
  | zero => omega
  | succ fuel ih =>
    by_cases done : i = xs.length
    · simp [iterate, turn, state, fn0_3_turn1, done, same, diff, word]
    let n := min (xs.length-i) 120
    have go := advance xs ys f i a small same (by omega) aligned (by omega)
    rw [iterate, go]
    have more := ih (i+n) (a + word (diff ((xs.drop i).take n) ((ys.drop i).take n)))
      (by unfold n; omega) (by unfold n; omega) (by unfold n; omega) (by omega)
    refine more.trans ?_
    rw [diff_cut (xs.drop i) (ys.drop i) n, List.drop_drop, List.drop_drop]
    simp only [word, BitVec.ofNat_add, BitVec.add_assoc]

theorem tail (xs ys : List Word) (f : Nat) (hx : xs.length = 4) (hy : ys.length = 4) :
    oneBlock (applyBlock portable) f xs ys = some (word (diff xs ys)) := by
  have expose (zs : List Word) (hz : zs.length = 4) : ∃ a b c d, zs = [a,b,c,d] := by
    match zs with
    | [a,b,c,d] => exact ⟨_,_,_,_,rfl⟩
    | [] | [_] | [_,_] | [_,_,_] | _::_::_::_::_::_ => simp at hz
  obtain ⟨_,_,_,_,rfl⟩ := expose xs hx
  obtain ⟨_,_,_,_,rfl⟩ := expose ys hy
  exact four _ _ _ _ _ _ _ _ _

-- Only the schedule that handles the odd row first needs commutativity
-- and the empty-tail computation when simplifying its initial state.
set_option linter.unusedSimpArgs false in
theorem scan (xs ys : List Word) (f : Nat) (small : xs.length < 2^32)
    (same : xs.length = ys.length) (aligned : xs.length%4 = 0) (enough : xs.length/8 < f) :
    entry0 (applyBlock machine) f xs ys = some (word (diff xs ys)) := by
  rw [entry0_equivalent]
  by_cases only : xs.length = 4
  · have answer := tail xs ys f only (by omega)
    unfold oneBlock at answer
    simp [entry0, fn1_0, fn0_3, requireTrue, modulo, only, ← same, answer]
  let n := xs.length-xs.length%8
  have le : n ≤ xs.length := by unfold n; omega
  have re : n ≤ ys.length := by omega
  have lx : (xs.take n).length = n := List.length_take_of_le le
  have ly : (ys.take n).length = n := List.length_take_of_le re
  have main := outer (xs.take n) (ys.take n) f f 0 (seed (word (diff (xs.drop n) (ys.drop n)))) (by omega) (by omega) (by omega)
    (by rw [lx]; unfold n; omega) (by omega) (by omega)
  simp only [lx, List.drop_zero] at main
  unfold n at main
  rw [diff_cut xs ys n]
  by_cases rem : xs.length%8 = 4
  · have last := tail (xs.drop n) (ys.drop n) f
      (by rw [List.length_drop]; unfold n; omega)
      (by rw [List.length_drop]; unfold n; omega)
    unfold n at last ⊢
    simp [rem, word, state, turn, seed] at main
    simp [rem, word, oneBlock] at last
    simp [entry0, fn1_0, fn0_3, requireTrue, modulo, minus, first, suffix,
      ← same, only, aligned, small, show 4 ≤ xs.length by omega, Nat.sub_le, main, rem, last, word, BitVec.ofNat_add, BitVec.add_comm]
  · have complete : n = xs.length := by unfold n; omega
    have zero : xs.length%8 = 0 := by omega
    simp [zero, seed, turn, state, diff, word] at main
    simp [entry0, fn1_0, fn0_3, requireTrue, modulo, minus, first,
      ← same, only, aligned, small, complete, zero, main, diff, word]

theorem diff_bound (xs ys : List Word) : diff xs ys ≤ xs.length * 64 := by
  induction xs generalizing ys with
  | nil => simp [diff]
  | cons a xs ih =>
    cases ys with
    | nil => simp [diff]
    | cons b ys =>
      rw [diff, List.length_cons, Nat.succ_mul]
      have := ones_le 64 (a ^^^ b)
      have := ih ys
      omega

theorem pixels (xs ys : List Word) (f : Nat) (small : xs.length < 2^32)
    (enough : xs.length/8 < f) :
    (entry0 (applyBlock machine) f xs ys).map BitVec.toNat =
      if xs.length = ys.length ∧ xs.length % 4 = 0 then some (diff xs ys) else none := by
  by_cases same : xs.length = ys.length
  · by_cases aligned : xs.length%4 = 0
    · have fits : diff xs ys < 2^64 := by have := diff_bound xs ys; omega
      rw [scan xs ys f small same aligned enough]
      simp [word, Nat.mod_eq_of_lt fits, aligned, ← same]
    · simp [entry0, fn1_0, requireTrue, modulo, ← same, aligned, small]
  · by_cases y : ys.length < 2^32 <;> simp [entry0, fn1_0, requireTrue, same, small, y]

#print axioms pixels
end Laser.Machine.Caller.Pixels
