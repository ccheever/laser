-- @ref LLP 0049.017.013.005#one-reusable-argument
namespace Local.Final

abbrev Bindings := Nat → E

def instantiate (a s : Bindings) : E → E
  | .arg i => a i
  | .sample i => s i
  | .lit v => .lit v
  | .clip e => instantiate a s e
  | .calc f l r => .calc f (instantiate a s l) (instantiate a s r)
  | .choose t y n => .choose (instantiate a s t) (instantiate a s y) (instantiate a s n)

def evaluate (xs : Bindings) (a s : Inputs) : Inputs := fun i => (xs i).eval a s

theorem applied (a s : Bindings) (x : E) (r m : Inputs) :
    (instantiate a s x).eval r m = x.eval (evaluate a r m) (evaluate s r m) := by
  induction x <;> simp_all only [instantiate,E.eval,evaluate]

def actuals (xs : List E) : Bindings := fun i => xs[i]?.getD (.lit 0)

theorem actualValues (xs : List E) (a s : Inputs) :
    evaluate (actuals xs) a s = vector (xs.map (fun x => x.eval a s)) := by
  funext j
  simp only [actuals,evaluate,vector,List.getElem?_map]
  cases xs[j]? <;> rfl

-- No default from vector, actuals or the initial sample map may be
-- observed. Check each use against its own header and path prefix.
def bound (argc n : Nat) : E → Bool
  | .arg j => j < argc
  | .sample j => j < n
  | .lit _ => true
  | .clip x => bound argc n x
  | .calc _ x y => bound argc n x && bound argc n y
  | .choose x y z => bound argc n x && bound argc n y && bound argc n z

def valid (argc n : Nat) (x : E) := Group.small x && bound argc n x

def ready (slots n : Nat) : Visit → Bool
  | .next xs => xs.length == slots && xs.all (valid (2+slots) n)
  | .read b t => (b == 0 || b == 2) && ready slots (n+1) t
  | .write b x t => (b == 0 || b == 2) && valid (2+slots) n x && ready slots n t
  | .call d xs t => xs.length == d.arity && valid d.arity 0 d.result &&
    xs.all (valid (2+slots) n) && ready slots (n+1) t
  | .branch v y z => valid (2+slots) n v && ready slots n y && ready slots n z

def usable (argc slots : Nat) (p : Plan) :=
  p.initial.length == slots && p.initial.all (valid argc 0) && valid argc 0 p.miss &&
    valid (2+slots) 0 p.result && ready slots 0 p.body

-- Symbolic values of the two current cells. Samples in the resulting
-- expressions name the original roots, never positions in a trace.
structure Row where
  first : E
  second : E
  env : Bindings

def Row.read (f : Row) (b : Nat) := if b = 0 then f.first else f.second

def Row.write (f : Row) (b : Nat) (x : E) : Row :=
  if b = 0 then { f with first := x } else { f with second := x }

def Row.bind (f : Row) (n : Nat) (x : E) : Row :=
  {f with env := fun j => if j = n then x else f.env j}

def Row.load (f : Row) := instantiate E.arg f.env

def Row.call (f : Row) (d : Summary) (xs : List E) :=
  instantiate (actuals (xs.map f.load)) (fun _ => .lit 0) d.result

def transfer (f : Row) (n : Nat) : Visit → Option (List E)
  | .next xs => do
    let out := f.first::f.second::xs.map f.load
    guard (out.all Group.small)
    return out
  | .read b t => transfer (f.bind n (f.read b)) (n+1) t
  | .write b x t => do
    let v := f.load x
    guard (Group.small v)
    transfer (f.write b v) n t
  | .call d xs t => do
    guard ((xs.map f.load).all Group.small)
    let v := f.call d xs
    guard (Group.small v)
    transfer (f.bind n v) (n+1) t
  | .branch v y z => do
    let test := f.load v
    guard (Group.small test)
    Group.picks test (← transfer f n y) (← transfer f n z)

theorem loadValue (f : Row) (x : E) (a m : Inputs) :
    (f.load x).eval a m = x.eval a (evaluate f.env a m) :=
  applied _ _ _ _ _

theorem callValue (f : Row) (d : Summary) (xs : List E) (a m : Inputs) :
    (f.call d xs).eval a m =
    d.result.eval (vector (xs.map fun x => x.eval a (evaluate f.env a m))) (fun _ => 0) := by
  rw [Row.call, applied, actualValues]
  simp only [List.map_map,Function.comp_def,loadValue]
  rfl

theorem nextSample (f : Row) (n : Nat) (x : E) (a m : Inputs) :
    evaluate (f.bind n x).env a m = fun j =>
      if j = n then x.eval a m else evaluate f.env a m j := by
  funext j
  simp only [evaluate,Row.bind]
  split <;> rfl

def current (s : State) (i : Nat) : List Word :=
  s.mem 0 i :: s.mem 2 i :: s.carry

def Matches (f : Row) (i : Nat) (a m : Inputs) (s : State) :=
  f.first.eval a m = s.mem 0 i ∧ f.second.eval a m = s.mem 2 i

theorem interpreted {slots n i : Nat} {f : Row} {s : State} {out : List E}
    {a m : Inputs} {t : Visit} (h : ready slots n t) (start : Matches f i a m s)
    (ok : transfer f n t = some out) :
    out.map (fun x => x.eval a m) =
      current (t.run i a s (evaluate f.env a m) n) i := by
  induction t generalizing n f s out with
  | next xs =>
    simp [transfer,guard,Option.bind_eq_some_iff] at ok
    obtain ⟨_,rfl⟩ := ok
    simp only [List.map,List.map_map,Function.comp_def,loadValue,current,Visit.run,start.1,start.2]
  | read b t ih =>
    simp only [ready,Bool.and_eq_true,Bool.or_eq_true,beq_iff_eq] at h
    have value : (f.read b).eval a m = s.mem b i := by
      rcases h.1 with rfl | rfl
      · exact start.1
      · exact start.2
    let next := {s with history := Event.read b i (s.mem b i) :: s.history}
    have cont := ih (f := f.bind n (f.read b)) (s := next) h.2 start ok
    rw [nextSample,value] at cont
    rw [Visit.run]
    exact cont
  | write b x t ih =>
    simp only [ready,Bool.and_eq_true,Bool.or_eq_true,beq_iff_eq] at h
    simp [transfer,guard,Option.bind_eq_some_iff] at ok
    let next := s.put b i ((f.load x).eval a m)
    have rel : Matches (f.write b (f.load x)) i a m next := by
      rcases h.1.1 with rfl | rfl <;> simp [Matches,Row.write,next,State.put,start.1,start.2]
    have cont := ih h.2 rel ok.2
    rw [Visit.run,← loadValue]
    rcases h.1.1 with rfl | rfl <;> exact cont
  | call d xs t ih =>
    simp only [ready,Bool.and_eq_true] at h
    simp [transfer,guard,Option.bind_eq_some_iff] at ok
    let actual := xs.map (fun x => x.eval a (evaluate f.env a m))
    let value := d.result.eval (vector actual) (fun _ => 0)
    let next := {s with history := Event.call d.id actual value :: s.history}
    have cont := ih (f := f.bind n (f.call d xs)) (s := next) h.2 start ok.2.2
    rw [nextSample,callValue] at cont
    rw [Visit.run]
    exact cont
  | branch v y z yh zh =>
    simp only [ready,Bool.and_eq_true] at h
    simp [transfer,guard,Option.bind_eq_some_iff] at ok
    obtain ⟨_,xs,hx,ys,hy,join⟩ := ok
    have r := Group.picked join a m
    simp only [wordsAt,loadValue,yh h.1.2 start hx,zh h.2 start hy] at r
    rw [r,Visit.run]
    split <;> rfl

theorem outside {t : Visit} {slots n : Nat} (h : ready slots n t)
    (i : Nat) (a v : Inputs) (s : State) (b : Nat) (h0 : b ≠ 0) (h2 : b ≠ 2) :
    (t.run i a s v n).mem b i = s.mem b i := by
  induction t generalizing s n v with
  | next => rfl
  | read _ _ ih | call _ _ _ ih =>
    simp only [ready,Bool.and_eq_true] at h
    simp only [Visit.run]
    exact ih h.2 _ _
  | write d x t ih =>
    simp only [ready,Bool.and_eq_true,Bool.or_eq_true,beq_iff_eq] at h
    have ne : b ≠ d := by rcases h.1.1 with rfl | rfl <;> assumption
    rw [Visit.run,ih h.2]
    exact distinct _ _ _ _ _ _ (.inl ne)
  | branch x y z yh zh =>
    simp only [ready,Bool.and_eq_true] at h
    simp only [Visit.run]
    split
    · exact yh h.1.2 _ _
    · exact zh h.2 _ _

def seed : Row := ⟨.sample 0,.sample 2,fun _ => .lit 0⟩
def SameState (x y : State) := x.mem = y.mem ∧ x.carry = y.carry

def step (t : Visit) (i n : Nat) (s : State) :=
  t.run i (atHeader s i n) s (fun _ => 0) 0

theorem rowValue {t : Visit} {slots : Nat} (h : ready slots 0 t)
    {xs : List E} (ok : transfer seed 0 t = some xs) (s : State) (i n : Nat) :
    xs.map (fun x => x.eval (atHeader s i n) (fun b => s.mem b i)) =
      current (step t i n s) i :=
  interpreted (a := atHeader s i n) (m := fun b => s.mem b i)
    (s := s) (i := i) h ⟨rfl,rfl⟩ ok

structure Equivalent (x y : Visit) : Prop where
  related : ∀ i n s t, SameState s t → SameState (step x i n s) (step y i n t)

theorem oneStep {x y : Visit} {slots : Nat} {xs ys : List E}
    (hx : ready slots 0 x) (hy : ready slots 0 y)
    (l : transfer seed 0 x = some xs) (r : transfer seed 0 y = some ys)
    (ok : Group.sameList xs ys) : Equivalent x y := by
  constructor
  intro i n s t st
  have header : atHeader s i n = atHeader t i n := by simp only [atHeader,st.2]
  have equal : current (step x i n s) i = current (step y i n t) i := by
    rw [← rowValue hx l,← rowValue hy r,header,st.1]
    exact Group.sameList_eval ok _ _
  simp only [current,List.cons.injEq] at equal
  refine ⟨?_,equal.2.2⟩
  funext b j
  unfold step
  by_cases same : j = i
  · subst j
    by_cases a : b = 0
    · subst b; exact equal.1
    by_cases c : b = 2
    · subst b; exact equal.2.1
    rw [outside hx _ _ _ _ _ a c,outside hy _ _ _ _ _ a c,st.1]
  rw [x.elsewhere _ _ _ _ _ _ _ same,y.elsewhere _ _ _ _ _ _ _ same,st.1]

theorem iterate {x y : Visit} (ok : Equivalent x y) (n i : Nat) (s t : State)
    (h : SameState s t) : SameState (execute x n i s) (execute y n i t) := by
  induction n generalizing i s t with
  | zero => exact h
  | succ n ih => rw [execute,execute]; exact ih _ _ _ (ok.related i (n+1) s t h)

inductive Verdict where
  | invalid | budget | change | agrees
  deriving DecidableEq

def comparePlans (argc slots : Nat) (p q : Plan) : Verdict :=
  if usable argc slots p && usable argc slots q then
    match transfer seed 0 p.body, transfer seed 0 q.body with
    | some x, some y =>
      if Group.sameList x y && Group.same p.miss q.miss &&
          Group.sameList p.initial q.initial && Group.same p.result q.result then
        .agrees
      else .change
    | _, _ => .budget
  else .invalid

def visible (x : Answer) := (x.result,x.cells)

theorem sound {argc slots : Nat} {p q : Plan} (ok : comparePlans argc slots p q = .agrees)
    (r : Wide) (m : Memory) :
    (q.checkedRun r m).map visible = some (visible (p.run r m)) ∧
    ∀ d j, (low r 1).toNat ≤ j → (p.run r m).cells d j = m d j := by
  unfold comparePlans at ok
  split at ok <;> try contradiction
  rename_i validBoth
  simp only [Bool.and_eq_true,usable] at validBoth
  split at ok <;> try contradiction
  rename_i xs ys left right
  split at ok <;> try contradiction
  rename_i consistent
  simp only [Bool.and_eq_true] at consistent
  obtain ⟨⟨⟨rows,miss⟩,init⟩,result⟩ := consistent
  have eqv := oneStep validBoth.1.2 validBoth.2.2 left right rows
  refine ⟨?_,(agree p r m).2⟩
  rw [(agree q r m).1]
  simp only [Option.map_some,Option.some.injEq,Plan.run,visible]
  split
  · rw [Group.same_eval miss]
  · rw [Group.sameList_eval init]
    let first : State := ⟨m,q.initial.map (fun x => x.eval (low r) (fun _ => 0)),[]⟩
    have both := iterate eqv (low r 1).toNat 0 first first ⟨rfl,rfl⟩
    simp only [atHeader, first] at both ⊢
    rw [both.1,both.2,Group.same_eval result]

-- Explicit host projection for both initialized views. Values at the
-- boundary are initial words. Later writes use the evolving State.mem.
def address (r : Wide) (b i : Nat) := (r b).toNat + 4*i

def Storage (r : Wide) (m : Memory) (host : Nat → Option Word) :=
  ∀ b, (b = 0 ∨ b = 2) → ∀ i, i < (low r (b+1)).toNat →
    address r b i % 4 = 0 ∧ address r b i + 4 ≤ 2^64 ∧
    host (address r b i) = some (m b i)

theorem initialized (r : Wide) (m : Memory) (host : Nat → Option Word)
    (h : Storage r m host) (i n : Nat) (here : Ready (low r 1) (low r 3) i (n+1)) :
    ∀ b, b = 0 ∨ b = 2 → address r b i % 4 = 0 ∧ address r b i + 4 ≤ 2^64 ∧
      host (address r b i) = some (m b i) := by
  intro b base
  apply h b base
  unfold Ready at here
  rcases base with rfl | rfl
  · change i < (low r 1).toNat; omega
  · change i < (low r 3).toNat; omega

end Local.Final
