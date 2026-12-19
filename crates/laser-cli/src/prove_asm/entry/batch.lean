-- @ref LLP 0049.017.013.006#the-reusable-check
namespace Batch
open Local Local.Final Group

-- Moving a subtraction into one of several sums must preserve the sign
-- of the entire subtrahend. In particular a - (b - c) is not a - b - c.
-- @ref LLP 0049.017.013.007#obligations-at-a-join
-- A horizontal reduction may happen before subtracting the lanes.
def negSum : E → E
  | .calc .plus x y => .calc .plus (negSum x) (negSum y)
  | x => .calc .minus (.lit 0) x

theorem neg_ok (x : E) (a m : Inputs) :
    (negSum x).eval a m = -x.eval a m := by
  induction x with
  | «calc» op x y h k =>
    cases op <;> simp [negSum,E.eval,operate,h,k,BitVec.sub_eq_add_neg]
    rw [BitVec.neg_add, BitVec.sub_eq_add_neg]
  | _ => simp [negSum,E.eval,operate,BitVec.sub_eq_add_neg]

def additive : E → E
  | .calc op x y =>
    match op with
    | .minus => .calc .plus (additive x) (negSum (additive y))
    | _ => .calc op (additive x) (additive y)
  | .clip x => additive x
  | .choose v x y => .choose (additive v) (additive x) (additive y)
  | x => x

theorem add_ok (x : E) (a m : Inputs) :
    (additive x).eval a m = x.eval a m := by
  induction x with
  | «calc» op x y h k =>
    cases op <;> simp only [additive,E.eval,operate,neg_ok,h,k]
    simp [BitVec.sub_eq_add_neg]
  | _ => simp_all [additive,E.eval]

def equal (x y : E) := same x y || (small x && small y && same (additive x) (additive y))

theorem equal_ok {x y} (ok : equal x y) (a m : Inputs) : x.eval a m = y.eval a m := by
  simp only [equal,Bool.or_eq_true,Bool.and_eq_true] at ok
  rcases ok with h|h
  · exact same_eval h _ _
  rw [← add_ok x,← add_ok y]
  exact same_eval h.2 _ _

def allEqual : List E → List E → Bool
  | [], [] => true
  | x::xs, y::ys => equal x y && allEqual xs ys
  | _, _ => false

def evaluateAll (xs : List E) (a m : Inputs) := xs.map (fun x => x.eval a m)

theorem all_ok {xs ys} (h : allEqual xs ys) (a m : Inputs) :
    evaluateAll xs a m = evaluateAll ys a m := by
  unfold evaluateAll
  induction xs generalizing ys with
  | nil => cases ys <;> simp_all [allEqual]
  | cons x xs ih =>
    cases ys with
    | nil => exact nomatch h
    | cons y ys =>
      simp only [allEqual,Bool.and_eq_true] at h
      rw [List.map,List.map,equal_ok h.1,ih h.2]

-- Only roots 0 and 2 exist. Reserve four sample names per pair so
-- the old one-visit theorem can use its original two root numbers.
abbrev Window := Nat → Nat → E
def fresh : Window := fun b j => .sample (4*j+b)
def inputs (mem : Memory) (i : Nat) : Inputs :=
  fun k => mem (k%4) (i + k/4)

def applyWindow (cells : Window) (a m : Inputs) (i width : Nat) (old : Memory) : Memory :=
  fun b j => if (b = 0 ∨ b = 2) ∧ i ≤ j ∧ j < i+width
    then (cells b (j-i)).eval a m else old b j

-- One unfolded portable row contains two final cells then all carries.
-- Its samples refer solely to the untouched inputs of that one index.
-- @ref LLP 0049.017.013.009#one-final-transition
-- Every row pays the same memory obligations. The consumer determines
-- what must still be live after the last row.
def covers (facts : Facts) (row : List E) (cells : Window) (post : Frame → Bool) :
    Nat → Nat → Frame → Bool
  | 0, _, f => post f
  | k+1, j, f =>
    match row with
    | x::y::vs =>
      f.values.all small &&
      equal (plug f (4*j) x) (replace facts (cells 0 j)) &&
      equal (plug f (4*j) y) (replace facts (cells 2 j)) &&
      covers facts row cells post k (j+1) (f.next (4*j) vs)
    | _ => false

theorem header (s : State) (i n : Nat) :
    atHeader s i n = slots (BitVec.ofNat 32 i) (BitVec.ofNat 32 n) s.carry := by
  funext j
  match j with | 0 | 1 | _+2 => rfl

def Tracks (f : Frame) (a m : Inputs) (s : State) (i n : Nat) :=
  f.args a m = atHeader s i n ∧ evaluateAll f.values a m = s.carry

theorem next_header (f : Frame) (b : Nat) (vs : List E) (a m : Inputs)
    (s t : State) (i n : Nat)
    (start : f.args a m = atHeader s i (n+1))
    (out : evaluateAll vs (atHeader s i (n+1)) (shift b m) = t.carry) :
    Tracks (f.next b vs) a m t (i+1) n := by
  have hi := congrFun start 0
  have hn := congrFun start 1
  change f.index.eval a m = BitVec.ofNat 32 i at hi
  change f.left.eval a m = BitVec.ofNat 32 (n+1) at hn
  have he : evaluateAll (f.next b vs).values a m = t.carry := by
    simp only [Frame.next,evaluateAll,List.map_map,Function.comp_def,plugged,start]
    exact out
  refine ⟨?_,he⟩
  rw [header]
  change slots _ _ (evaluateAll _ _ _) = _
  rw [he]
  have dec (v : Word) : v + 1 - 1 = v := by
    rw [BitVec.sub_eq_add_neg, BitVec.add_assoc, show (1 : Word) + -1 = 0 from rfl]
    exact BitVec.add_zero v
  simp [Frame.next,Sums.simplified,E.eval,operate,hi,hn,BitVec.ofNat_add]
  exact congrArg (fun l => slots _ l t.carry) (dec (BitVec.ofNat 32 n))

def Root (b : Nat) := b = 0 ∨ b = 2

-- The already visited prefix and everything outside the group agree
-- with the final window. The suffix still denotes the original inputs.
theorem splitRun {facts : Facts} {row : List E} {post : Frame → Bool} {cells : Window}
    {t : Visit} {count : Nat} (ready : Local.Final.ready count 0 t)
    (ok : transfer seed 0 t = some row)
    (a m : Inputs) (keep : Holds facts a) (target : Memory) (rest : Nat)
    (k j i : Nat) (f : Frame) (s : State)
    (matchRows : covers facts row cells post k j f)
    (start : Tracks f a m s i (k+rest))
    (outside : ∀ b p, ¬ (Root b ∧ i ≤ p ∧ p < i+k) → s.mem b p = target b p)
    (reads : ∀ b, Root b → ∀ d, d < k → m (4*(j+d)+b) = s.mem b (i+d))
    (writes : ∀ b, Root b → ∀ d, d < k → (cells b (j+d)).eval a m = target b (i+d)) :
    ∃ u last, execute t (k+rest) i s = execute t rest (i+k) u ∧
      u.mem = target ∧ Tracks last a m u (i+k) rest ∧ post last := by
  induction k generalizing j i f s with
  | zero =>
    simp only [Nat.zero_add] at start
    refine ⟨s,f,by rw [Nat.zero_add,Nat.add_zero],funext fun b => funext fun p =>
      outside b p (by omega),by simpa only [Nat.add_zero] using start,matchRows⟩
  | succ k ih =>
    rw [Nat.succ_add] at start ⊢
    cases row with
    | nil => exact nomatch matchRows
    | cons x xs =>
      cases xs with
      | nil => exact nomatch matchRows
      | cons y vs =>
        simp only [covers,Bool.and_eq_true] at matchRows
        let u := step t i (k+rest+1) s
        have pair : Matches seed i (atHeader s i (k+rest+1)) (shift (4*j) m) s :=
          ⟨reads 0 (.inl rfl) 0 (Nat.zero_lt_succ _), reads 2 (.inr rfl) 0 (Nat.zero_lt_succ _)⟩
        have h := interpreted (t := t) ready pair ok
        simp only [List.map,current,List.cons.injEq] at h
        have good (b : Nat) (hb : Root b) (v : E)
            (yes : equal (plug f (4*j) v) (replace facts (cells b j)))
            (eq : v.eval (atHeader s i (k+rest+1)) (shift (4*j) m) = u.mem b i) :
            u.mem b i = target b i := by
          have hv := equal_ok yes a m
          rw [plugged,start.1,replace_eval keep] at hv
          exact eq.symm.trans (hv.trans (writes b hb 0 (Nat.zero_lt_succ _)))
        have framed : ∀ b p, ¬ (Root b ∧ i+1 ≤ p ∧ p < i+1+k) → u.mem b p = target b p := by
          intro b p out
          by_cases atI : p = i
          · subst p
            by_cases isRoot : Root b
            · rcases isRoot with rfl | rfl
              · exact good 0 (.inl rfl) x matchRows.1.1.2 h.1
              · exact good 2 (.inr rfl) y matchRows.1.2 h.2.1
            · exact (Local.Final.outside ready i _ _ s b (fun e => isRoot (.inl e))
                (fun e => isRoot (.inr e))).trans (outside b i (fun e => isRoot e.1))
          · exact (t.elsewhere i _ _ _ _ _ _ atI).trans (outside b p (fun bad => out ⟨bad.1,by omega,by omega⟩))
        have head := next_header f (4*j) vs a m s u i (k+rest) start.1 h.2.2
        obtain ⟨v,last,hv,final⟩ := ih (j+1) (i+1) _ u matchRows.2 head framed
          (by
            intro b hb d hd
            unfold u step
            rw [t.elsewhere _ _ _ _ _ _ _ (by omega),Nat.add_assoc,Nat.add_assoc,
              Nat.add_comm 1 d]
            exact reads b hb (d+1) (by omega))
          (by
            intro b hb d hd
            rw [Nat.add_assoc,Nat.add_assoc,Nat.add_comm 1 d]
            exact writes b hb (d+1) (by omega))
        rw [show i+k.succ = i+1+k by omega]
        exact ⟨v,last,by rw [execute]; exact hv,final⟩

end Batch
