-- @ref LLP 0049.017.012.002#independent-edits-under-a-single-loan
-- Oriented from source order to hardware order. Even under an
-- exclusive loan, no load/load or store/store exchange is allowed.
namespace Commute
open Group Blocks Ranges

inductive Log : List Event → List Event → Prop
  | refl (xs) : Log xs xs
  | step (e) {xs ys} : Log xs ys → Log (e :: xs) (e :: ys)
  | trans {xs ys zs} : Log xs ys → Log ys zs → Log xs zs
  | pass {i j} (h : i ≠ j) (x y tail) :
      Log (.write i x :: .read j y :: tail) (.read j y :: .write i x :: tail)

theorem Log.members {xs ys} (h : Log xs ys) (e : Event) : e ∈ xs ↔ e ∈ ys := by
  induction h with
  | refl => rfl
  | step _ _ ih => simp only [List.mem_cons, ih]
  | trans _ _ h k => exact h.trans k
  | pass => simp only [List.mem_cons, or_left_comm]

-- These projections retain order and repeats. Membership alone
-- would not distinguish two stores of the same value from one.
def reads : Event → Bool
  | .read .. => true
  | .write .. => false

theorem Log.filter {xs ys} (h : Log xs ys) (keep : Event → Bool)
    (independent : ∀ i j x y, i ≠ j → keep (.write i x) → keep (.read j y) = false) :
    xs.filter keep = ys.filter keep := by
  induction h with
  | refl => rfl
  | step _ _ ih => simp only [List.filter_cons, ih]
  | trans _ _ h k => exact h.trans k
  | @pass i j ne x y tail =>
    cases yes : keep (.write i x) with
    | false => cases other : keep (.read j y) <;> simp [yes, other]
    | true => simp [yes, independent i j x y ne yes]

def Histories (xs ys : List Event) :=
  xs.filter reads = ys.filter reads ∧
  xs.filter (fun e => !reads e) = ys.filter (fun e => !reads e) ∧
  ∀ k, xs.filter (fun e => e.atIndex == k) = ys.filter (fun e => e.atIndex == k)

theorem Log.histories {xs ys} (h : Log xs ys) : Histories xs ys := by
  refine ⟨h.filter _ ?_, h.filter _ ?_, fun k => h.filter _ ?_⟩
  · simp [reads]
  · simp [reads]
  · intro i j x y ne same
    simp only [Event.atIndex, beq_iff_eq] at same
    simp [Event.atIndex, ← same, Ne.symm ne]

inductive Same : Option Answer → Option Answer → Prop
  | none : Same none none
  | some {st x m rest es fs} (h : Log es fs) :
      Same (some ⟨st,x,m,es,rest⟩) (some ⟨st,x,m,fs,rest⟩)

theorem Same.refl (x) : Same x x := by
  cases x with
  | none => exact .none
  | some a => exact .some (.refl _)

theorem Same.trans {x y z} (a : Same x y) (b : Same y z) : Same x z := by
  cases a <;> cases b
  · exact .none
  · exact .some (.trans (by assumption) (by assumption))

theorem Same.before (e) {x y} (h : Same x y) :
    Same (x.map (Answer.before e)) (y.map (Answer.before e)) := by
  cases h with
  | none => exact .none
  | some ok => exact .some (.step e ok)

theorem Same.swap (tail : Option Answer) {i j} (h : i ≠ j) (x y : Word) :
    Same ((tail.map (Answer.before (.read j y))).map (Answer.before (.write i x)))
      ((tail.map (Answer.before (.write i x))).map (Answer.before (.read j y))) := by
  cases tail with
  | none => exact .none
  | some => exact .some (.pass h x y _)

def Equivalent (len : Nat) (spec impl : Option Answer) :=
  Same spec impl ∧
  (∀ a b, spec = some a → impl = some b → Histories a.events b.events) ∧
  ∀ z ∈ [spec, impl], ∃ a, z = some a ∧ a.status = 0 ∧
    ∀ e ∈ a.events, AccessOK len e

theorem conclude {len x y z} (exactRun : Together len x y) (agree : Same y z) :
    Equivalent len x z := by
  obtain ⟨a,rfl,rfl,zero,bound⟩ := exactRun
  refine ⟨agree,?_⟩
  cases agree with
  | some eq =>
    refine ⟨?_,?_⟩
    · intro a b ha hb
      cases ha
      cases hb
      exact eq.histories
    intro b member
    simp only [List.mem_cons, List.not_mem_nil, or_false] at member
    rcases member with rfl | rfl
    · exact ⟨_,rfl,zero,bound⟩
    · exact ⟨_,rfl,zero,fun e he => bound e ((eq.members e).mpr he)⟩

-- A trial difference suggests a small forward offset. The decision
-- requires the identity for all inputs, in wrapping word arithmetic.
def delta (i j : E) := i.eval emptyInputs emptyInputs - j.eval emptyInputs emptyInputs

def separate (i j : E) :=
  delta i j != 0 && same i (.calc .plus j (.lit (delta i j).toNat))

theorem distinct {i j} (h : separate i j) (a s : Inputs) :
    (j.eval a s).toNat ≠ (i.eval a s).toNat := by
  simp only [separate, Bool.and_eq_true, bne_iff_ne] at h
  intro eq
  have e := same_eval h.2 a s
  simp only [E.eval, operate, BitVec.ofNat_toNat, BitVec.setWidth_eq] at e
  have := BitVec.eq_of_toNat_eq eq
  exact h.1 (by bv_omega)

def movable (n : Nat) (i j x : E) :=
  earlier n j && earlier n x && decide ((delta i j).toNat ≤ 256) && separate i j

-- Insert a physical read into a suffix already in comparison order.
-- The suffix numbers samples as if this read had already happened.
def insertRead (n : Nat) (i : E) : Trip → Trip
  | .write j x rest =>
    if movable n i j x then .write j x (insertRead n i rest)
    else .read i (.write j x rest)
  | .span j k rest =>
    -- An earlier store's span may precede several adjacent load
    -- groups. Stop at a later group's span, even for equal widths.
    if earlier n j && (k != 0 && decide ((delta i j).toNat ≤ 256)) then .span j k (insertRead n i rest)
    else .read i (.span j k rest)
  | t => .read i t

theorem readWrite (n : Nat) (i j x : E) (t : Trip) (a s : Inputs) (m : Cells)
    (len : Nat) (k : Next) (ok : movable n i j x) :
    Same ((Trip.write j x (.read i t)).run (wordsAt a) len k m s n)
      ((Trip.read i (.write j x t)).run (wordsAt a) len k m s n) := by
  simp only [movable, Bool.and_eq_true] at ok
  have ne := distinct ok.2 a s
  simp only [Trip.run]
  unfold wordsAt
  by_cases r : (i.eval a s).toNat < len
  · have sj := stable (Nat.le_refl n) j ok.1.1.1 a s (m (i.eval a s).toNat)
    have sx := stable (Nat.le_refl n) x ok.1.1.2 a s (m (i.eval a s).toNat)
    unfold put at sj sx
    simp only [sj, sx, ite_eq_left r, ite_eq_right (Ne.symm ne)]
    split
    · exact Same.swap _ ne _ _
    · exact .none
  · simp only [ite_eq_right r]
    split <;> exact .none

theorem insertedRead (n : Nat) (i : E) (t : Trip) (a s : Inputs) (m : Cells)
    (len : Nat) (k : Next) :
    Same ((insertRead n i t).run (wordsAt a) len k m s n)
      ((Trip.read i t).run (wordsAt a) len k m s n) := by
  induction t generalizing m with
  | write j x t ih =>
    rw [insertRead]
    split
    · rename_i ok
      refine Same.trans ?_ (readWrite n i j x t a s m len k ok)
      rw [Trip.run, Trip.run]
      split
      · exact Same.before _ (ih _)
      · exact .none
    · exact .refl _
  | span j count t ih =>
    rw [insertRead]
    split
    · rename_i ok
      have stableIdx := stable (Nat.le_refl n) j (Bool.and_eq_true_iff.mp ok).1
        a s (m (i.eval a s).toNat)
      unfold put at stableIdx
      simp only [Trip.run]
      unfold wordsAt
      by_cases h : SpanOK (j.eval a s).toNat count len
      · have step := ih m
        simp only [stableIdx, ite_eq_left h]
        exact step
      · simp only [stableIdx, ite_eq_right h]
        split <;> exact .none
    · exact .refl _
  | _ => exact .refl _

-- Span tests are pure. Let checks for later cells follow the
-- preceding stores back to the right place in the source walk.
def insertSpan (i : E) (count : Nat) : Trip → Trip
  | .span j k t => .span j k (insertSpan i count t)
  | .write j x t =>
    if count == 0 || delta i j == 0 then .span i count (.write j x t)
    else .write j x (insertSpan i count t)
  | t => .span i count t

theorem insertedSpan (i : E) (c : Nat) (t : Trip) (a s : Inputs) (m : Cells)
    (len n : Nat) (k : Next) :
    (insertSpan i c t).run (wordsAt a) len k m s n =
      (Trip.span i c t).run (wordsAt a) len k m s n := by
  induction t generalizing m with
  | write j x t ih =>
    rw [insertSpan]
    split
    · rfl
    · simp only [Trip.run, ih]
      split <;> split <;> rfl
  | span j k t ih =>
    simp only [insertSpan, Trip.run, ih]
    split <;> split <;> rfl
  | _ => rfl

def arrange : Trip → Nat → Trip
  | .span i count t, n => insertSpan i count (arrange t n)
  | .read i t, n => insertRead n i (arrange t (n+1))
  | .write i x t, n => .write i x (arrange t n)
  | .test v y z, n => .test v (arrange y n) (arrange z n)
  | .less v k y z, n => .less v k (arrange y n) (arrange z n)
  | t, _ => t

def Follows (k l : Next) := ∀ d i n vs m, Same (k d i n vs m) (l d i n vs m)

theorem arranged (enabled : Bool) (a : Inputs) (len : Nat) (k l : Next)
    (go : Follows k l) (t : Trip) (m : Cells) (s : Inputs) (n : Nat) :
    Same ((if enabled then arrange t n else t).run (wordsAt a) len k m s n)
      (t.run (wordsAt a) len l m s n) := by
  induction t generalizing n m s with
  | again => cases enabled <;> exact go ..
  | done => cases enabled <;> exact Same.refl _
  | span i c t ih =>
    cases enabled
    · simp only [Bool.false_eq_true, ↓reduceIte, Trip.run]
      split
      · exact ih _ _ _
      · exact .none
    · simp only [↓reduceIte, arrange, insertedSpan, Trip.run]
      split
      · exact ih _ _ _
      · exact .none
  | read i t ih =>
    cases enabled
    · simp only [Bool.false_eq_true, ↓reduceIte, Trip.run]
      split
      · exact Same.before _ (ih _ _ _)
      · exact .none
    · refine Same.trans (insertedRead n i (arrange t (n+1)) a s m len k) ?_
      simp only [Trip.run]
      split
      · exact Same.before _ (ih _ _ _)
      · exact .none
  | write i x t ih =>
    cases enabled <;> simp only [Bool.false_eq_true, ↓reduceIte, arrange, Trip.run] <;> split
    all_goals first | exact .none | exact Same.before _ (ih _ _ _)
  | test v y z hy hz | less v _ y z hy hz =>
    cases enabled <;> simp only [Bool.false_eq_true, ↓reduceIte, arrange, Trip.run] <;> split
    all_goals first | exact hy .. | exact hz ..

-- Drop jump markers only after all exchanges. A physical access
-- always has positive width, so no real extent check is erased.
def clear : Trip → Trip
  | .span i c t => if c = 0 ∧ i = .lit 0 then clear t else .span i c (clear t)
  | .read i t => .read i (clear t)
  | .write i x t => .write i x (clear t)
  | .test v a b => .test v (clear a) (clear b)
  | .less v k a b => .less v k (clear a) (clear b)
  | t => t

theorem cleared (a : Inputs) (len : Nat) (k : Next) (t : Trip) (m : Cells) (s : Inputs) (n : Nat) :
    (clear t).run (wordsAt a) len k m s n = t.run (wordsAt a) len k m s n := by
  induction t generalizing m s n with
  | span i c t ih =>
    rw [clear]
    split
    · rename_i h
      obtain ⟨rfl,rfl⟩ := h
      have live : SpanOK (wordsAt a (.lit 0) s).toNat 0 len := span_iff.mpr (Nat.zero_le _)
      rw [Trip.run, ite_eq_left live, ih]
    · simp only [Trip.run, ih]
  | read _ _ ih | write _ _ _ ih => simp only [clear, Trip.run, ih]
  | test _ _ _ h g | less _ _ _ _ h g => simp only [clear, Trip.run, h, g]
  | _ => rfl

structure Scope where
  enter : Bool
  labels : List Nat

def Scope.node (scope : Scope) (n : Node) :=
  {n with body := clear (if scope.labels.contains n.pc then arrange n.body 0 else n.body)}

def Scope.graph (scope : Scope) (g : Network) : Network :=
  ⟨clear (if scope.enter then arrange g.enter 0 else g.enter), g.nodes.map scope.node⟩

-- With any common continuation, a block outside the declared
-- range has exactly the same execution, including the entire log.
def ExactBlock (x y : Trip) :=
  ∀ a len k m s n, x.run (wordsAt a) len k m s n = y.run (wordsAt a) len k m s n

def Scope.Outside (sc : Scope) (g : Network) :=
  (sc.enter = false → ExactBlock (sc.graph g).enter g.enter) ∧
  ∀ node ∈ g.nodes, sc.labels.contains node.pc = false →
    ExactBlock (sc.node node).body node.body

theorem Scope.outside (sc : Scope) (g : Network) : sc.Outside g := by
  constructor
  · intro h a len k m s n
    simp only [graph, h, Bool.false_eq_true, ↓reduceIte, cleared]
  · intro node _ h a len k m s n
    simp only [Scope.node, h, Bool.false_eq_true, ↓reduceIte, cleared]

theorem Scope.lookup (scope : Scope) (g : Network) (d : Nat) :
    (scope.graph g).lookup d = (g.lookup d).map scope.node := by
  unfold graph Network.lookup
  rw [List.find?_map]
  rfl

theorem block (enable : Bool) (r : Wide) (len : Nat) (k l : Next) (go : Follows k l)
    (t : Trip) (m : Cells) :
    Same ((clear (if enable then arrange t 0 else t)).run (machineAt r) len k m emptyInputs 0)
      (t.run (machineAt r) len l m emptyInputs 0) := by
  have lowEq : machineAt r = wordsAt (low r) := by
    funext x s
    rw [machineValue, ← wordValue]
  rw [lowEq, cleared]
  exact arranged _ _ _ _ _ go _ _ _ _

theorem Scope.walk (scope : Scope) (g : Network) (len : Nat) (high : Nat → Inputs) (fuel : Nat) :
    Follows ((scope.graph g).walk len high fuel) (g.walk len high fuel) := by
  induction fuel with
  | zero => exact fun _ _ _ _ _ => .none
  | succ k ih =>
    intro d i left vs m
    simp only [Network.walk, scope.lookup]
    cases g.lookup d with
    | none => exact .none
    | some n =>
      exact block (scope.labels.contains n.pc) (widen (slots i left vs) (high k)) len _ _ ih n.body m

theorem Scope.budget (scope : Scope) (g : Network) (len : Nat) (tail : Rest) :
    tail.budget (scope.graph g) len = tail.budget g len := by
  induction tail <;> simp_all [Rest.budget, graph, Network.period]

theorem Scope.run (scope : Scope) (p : Program) (g : Network) (l : Nat)
    (r : Wide) (high : Nat → Inputs) (m : Cells) :
    Same (p.machineRun (scope.graph g) l r high m) (p.machineRun g l r high m) := by
  have period : (scope.graph g).period = g.period := by simp [graph, Network.period]
  rw [Program.machineRun, Program.machineRun, period, scope.budget]
  exact block scope.enter r _ _ _ (scope.walk g _ high _) g.enter m

def forRange (ps : List Param) (root request number : Nat) (rs : List Range) :
    Option Scope := do
  let view ← viewFor ps root
  guard (request == root && view.edit && number > 0)
  let section_ ← rs[number-1]?
  guard (writesView 257 section_.body)
  return ⟨number == 1,section_.points.map fun p => p.1.pc⟩

def accepts (grant : Option Scope) (p : Program) (g : Network) (mode : Bool) (l : Nat) :=
  grant.any fun scope =>
    g.enter.zeros && g.nodes.all (fun n => n.body.zeros) && validates p (scope.graph g) mode l

theorem accepted (grant : Option Scope) (p : Program) (g : Network) (mode : Bool) (l : Nat)
    (ok : accepts grant p g mode l) (r : Wide) (high : Nat → Inputs) (m : Cells) :
    g.enter.fullStatus ∧ (∀ node ∈ g.nodes, node.body.fullStatus) ∧
    ∃ sc, grant = some sc ∧
    Together (low r l).toNat (p.sourceRun l (low r) m) (p.machineRun (sc.graph g) l r high m) ∧
    Equivalent (low r l).toNat (p.sourceRun l (low r) m) (p.machineRun g l r high m) := by
  cases grant with
  | none => contradiction
  | some scope =>
    simp only [accepts, Option.any_some, Bool.and_eq_true] at ok
    obtain ⟨⟨first,nodes⟩,good⟩ := ok
    have checked := (Ranges.allLengths p (scope.graph g) mode l good r high m).2.2
    exact ⟨g.enter.status first, fun n h => n.body.status (List.all_eq_true.mp nodes n h),
      scope, rfl, checked, conclude checked (scope.run p g l r high m)⟩

end Commute
