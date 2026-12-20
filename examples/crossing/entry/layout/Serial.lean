-- @ref LLP 0049.017.013.013#page-composition
namespace Laser.Entry.Serial
open Local Local.Final

abbrev Cell := Word × Word
abbrev Block := List Cell
abbrev Action := Word → Cell → Word × Cell

-- Only the current cells and one scalar may influence the next
-- state. In particular the local offset and remaining count are
-- different for the same cell in a whole array and a page.
def portable : E → Bool
  | .arg i => i == 2
  | .sample i => i == 0 || i == 2
  | .lit _ => true
  | .clip x => portable x
  | .calc _ x y => portable x && portable y
  | .choose t x y => portable t && portable x && portable y

def eval (c : Word) (p : Cell) (e : E) :=
  e.eval (fun _ => c) (fun b => if b = 0 then p.1 else p.2)

theorem localEval {e : E} (h : portable e) (a m : Inputs) :
    e.eval a m = eval (a 2) (m 0,m 2) e := by
  unfold eval
  induction e with
  | arg i => simp [portable] at h; subst i; rfl
  | sample i =>
    simp [portable] at h
    rcases h with rfl|rfl <;> rfl
  | lit => rfl
  | clip _ ih => exact ih h
  | «calc» op x y l r =>
    simp [portable] at h
    simp only [E.eval,l h.1,r h.2]
  | choose t x y q l r =>
    simp only [portable,Bool.and_eq_true] at h
    simp only [E.eval,q h.1.1,l h.1.2,r h.2]

structure Rule where
  first : E
  second : E
  carry : E

def Rule.act (r : Rule) : Action := fun c p =>
  (eval c p r.carry,eval c p r.first,eval c p r.second)

def Rule.accepts (r : Rule) (p : Plan) : Bool :=
  decide (p.initial = [.arg 4] ∧ p.miss = .arg 4 ∧ p.result = .arg 2) &&
    portable r.first && portable r.second && portable r.carry &&
    ready 1 0 p.body &&
    (transfer seed 0 p.body).any fun row =>
      Batch.allEqual row [r.first,r.second,r.carry]

def cells (m : Memory) : Nat → Nat → Block
  | _,0 => []
  | i,n+1 => (m 0 i,m 2 i)::cells m (i+1) n

def scan (f : Action) (c : Word) : Block → Word × Block
  | [] => (c,[])
  | x::xs =>
    let head := f c x
    let tail := scan f head.1 xs
    (tail.1,head.2::tail.2)

theorem append (f : Action) (c : Word) (xs ys : Block) :
    scan f c (xs ++ ys) =
      let x := scan f c xs
      let y := scan f x.1 ys
      (y.1,x.2 ++ y.2) := by
  induction xs generalizing c with
  | nil => rfl
  | cons x xs ih => simp only [List.cons_append,scan,ih]

theorem before (v : Visit) (s : State) (i n b j : Nat) (lt : j < i) :
    (execute v n i s).mem b j = s.mem b j := by
  induction n generalizing s i with
  | zero => rfl
  | succ n ih =>
    rw [execute]
    exact (ih _ _ (by omega)).trans (v.elsewhere _ _ _ _ _ _ _ (by omega))

theorem later (v : Visit) (s : State) (i n j k : Nat) (lt : i < j) :
    cells (step v i n s).mem j k = cells s.mem j k := by
  induction k generalizing j with
  | zero => rfl
  | succ k ih =>
    rw [cells,cells,ih (j+1) (by omega)]
    unfold step
    rw [v.elsewhere _ _ _ _ _ _ _ (by omega),v.elsewhere _ _ _ _ _ _ _ (by omega)]

theorem one {r : Rule} {p : Plan} (ok : r.accepts p)
    {s : State} {c : Word} (init : s.carry = [c]) (i n : Nat) :
    let f := r.act c (s.mem 0 i,s.mem 2 i)
    current (step p.body i n s) i = [f.2.1,f.2.2,f.1] := by
  simp only [Rule.accepts,Bool.and_eq_true,Option.any_eq_true] at ok
  obtain ⟨⟨⟨⟨⟨_,a⟩,b⟩,d⟩,valid⟩,row,got,h⟩ := ok
  have root : atHeader s i n 2 = c := by simp [atHeader,init,vector]
  rw [← rowValue valid got]
  have eq := Batch.all_ok h (atHeader s i n) (fun j => s.mem j i)
  unfold Batch.evaluateAll at eq
  rw [eq]
  simp only [List.map,localEval a,localEval b,localEval d,root,Rule.act]

theorem many {r : Rule} {p : Plan} (ok : r.accepts p) (s : State) (c : Word)
    (init : s.carry = [c]) (i n : Nat) :
    let f := scan r.act c (cells s.mem i n)
    let t := execute p.body n i s
    t.carry = [f.1] ∧ cells t.mem i n = f.2 := by
  induction n generalizing c s i with
  | zero => exact ⟨init,rfl⟩
  | succ n ih =>
    have h := one ok init i (n+1)
    simp only [current,List.cons.injEq] at h
    have next := ih _ _ h.2.2 (i+1)
    rw [later p.body s i (n+1) (i+1) n (by omega)] at next
    change (execute p.body n (i+1) (step p.body i (n+1) s)).carry = _ ∧
        cells (execute p.body n (i+1) (step p.body i (n+1) s)).mem i (n+1) = _
    refine ⟨next.1,?_⟩
    rw [cells, before _ _ _ _ _ _ (by omega), before _ _ _ _ _ _ (by omega)]
    rw [h.1,h.2.1,next.2]
    rfl

structure Page where
  regs : Wide
  mem : Memory
  host : Batch.Host

def Page.args (p : Page) (c : Word) : Wide :=
  fun i => if i = 4 then ((p.regs 4).extractLsb' 32 32 ++ c) else p.regs i

def Page.count (p : Page) :=
  if (low p.regs 3).toNat < (low p.regs 1).toNat then 0 else (low p.regs 1).toNat

def Page.kept (p : Page) (m : Memory) :=
  ∀ b j, p.count ≤ j → m b j = p.mem b j

theorem origin (p : Page) (c : Word) : low (p.args c) 4 = c := by
  change (((p.regs 4).extractLsb' 32 32 ++ c) : BitVec (32+32)).setWidth 32 = c
  rw [BitVec.setWidth_append]
  simp

theorem reseed {p : Page} {ps : List Param} {n : Nat} (len : ps.length = 3)
    (own : Batch.Premises p.regs p.mem ps n p.host) (c : Word) :
    Batch.Premises (p.args c) p.mem ps n p.host := by
  have same : Batch.outPtr (p.args c) ps = Batch.outPtr p.regs ps := by
    unfold Batch.outPtr
    rw [len]
    rfl
  refine ⟨?_,?_,own.ordinary,?_,?_,own.apart,?_,own.frame,?_⟩
  · intro b hb
    rcases hb with rfl|rfl <;> apply own.initialized <;> simp
  · intro b hb
    rcases hb with rfl|rfl <;> apply own.endFits <;> simp [Batch.Root]
  · intro b hb
    rcases hb with rfl|rfl <;> apply own.readable <;> simp [Batch.Root]
  · intro b hb
    rcases hb with rfl|rfl <;> apply own.writable <;> simp [Batch.Root]
  · rw [same]
    exact own.output
  · rw [same]
    refine ⟨own.isolated.1,?_⟩
    intro b hb
    rcases hb with rfl|rfl <;> apply own.isolated.2 <;> simp [Batch.Root]

theorem observe {r : Rule} {plan : Plan} (ok : r.accepts plan) (p : Page) (c : Word) :
    let ans := plan.run (p.args c) p.mem
    (ans.result,cells ans.cells 0 p.count) = scan r.act c (cells p.mem 0 p.count) ∧
    p.kept ans.cells := by
  have shapes := ok
  simp only [Rule.accepts,Bool.and_eq_true] at shapes
  obtain ⟨⟨⟨⟨⟨form,_⟩,_⟩,_⟩,_⟩,_⟩ := shapes
  simp only [decide_eq_true_eq] at form
  obtain ⟨init,miss,res⟩ := form
  have saved := (agree plan (p.args c) p.mem).2
  have len : low (p.args c) 1 = low p.regs 1 := rfl
  have len' : low (p.args c) 3 = low p.regs 3 := rfl
  simp only [Plan.run,Page.kept,Page.count,len,len'] at saved ⊢
  split
  · simp [miss,E.eval,origin,cells,scan]
  · next good =>
    simp only [ite_eq_right good] at saved
    refine ⟨?_,saved⟩
    have h := many ok ⟨p.mem,[c],[]⟩ c rfl 0 (low p.regs 1).toNat
    simp only [init,res,List.map,E.eval,origin,atHeader,h.1,h.2,vector]
    simp

abbrev Call := Option Batch.Network × Page

def invoke (q : Option Batch.Network) (p : Page) (c : Word) :=
  q.bind fun g => g.run (p.args c) p.mem

def Refines (q : Option Batch.Network) (p : Page) (f : Action) :=
  ∀ c, ∃ d m, invoke q p c = some (d,m) ∧
    (d,cells m 0 p.count) = scan f c (cells p.mem 0 p.count) ∧ p.kept m

def feed (c : Word) : List Call → Option (Word × List Memory)
  | [] => some (c,[])
  | (q,p)::ps => do
    let (d,m) ← invoke q p c
    let (e,ms) ← feed d ps
    return (e,m::ms)

def input : List Call → Block
  | [] => []
  | (_,p)::ps => cells p.mem 0 p.count ++ input ps

def collect : List Call → List Memory → Block
  | (_,p)::ps,m::ms => cells m 0 p.count ++ collect ps ms
  | _,_ => []

def frames : List Call → List Memory → Prop
  | [],[] => True
  | (_,p)::ps,m::ms => p.kept m ∧ frames ps ms
  | _,_ => False

def Agrees (calls : List Call) (f : Action) (c : Word) :=
  ∃ d ms, feed c calls = some (d,ms) ∧
    (d,collect calls ms) = scan f c (input calls) ∧ frames calls ms

theorem chain {f : Action} {calls : List Call}
    (good : ∀ x ∈ calls, Refines x.1 x.2 f) (c : Word) : Agrees calls f c := by
  induction calls generalizing c with
  | nil => exact ⟨c,[],rfl,rfl,trivial⟩
  | cons x xs ih =>
    obtain ⟨q,p⟩ := x
    obtain ⟨d,m,step,row,kept⟩ := good (q,p) (by simp) c
    obtain ⟨e,ms,rest,rows,others⟩ := ih (fun y h => good y (by simp [h])) d
    refine ⟨e,m::ms,?_,?_,kept,others⟩
    · simp [feed,step,rest]
    · simp only [input,collect,append,← row,← rows]

theorem applyRule {s : Option Plan} {q : Option Batch.Network} {p : Page} {r : Rule}
    (ok : s.any r.accepts)
    (same : ∀ c, ∃ t g, s = some t ∧ q = some g ∧
      g.run (p.args c) p.mem = some (visible (t.run (p.args c) p.mem))) :
    Refines q p r.act := by
  intro c
  obtain ⟨t,g,hp,hq,correct⟩ := same c
  rw [hp] at ok
  have after := observe (r := r) (plan := t) ok p c
  refine ⟨(t.run (p.args c) p.mem).result,(t.run (p.args c) p.mem).cells,?_,after⟩
  rw [invoke,hq]
  exact correct

theorem series {f : Action} {q : Option Batch.Network} (xs : List Page) (c : Word)
    (ready : ∀ p ∈ xs, Refines q p f) :
    Agrees (xs.map fun p => (q,p)) f c := by
  apply chain
  intro x hx
  obtain ⟨p,h,rfl⟩ := List.mem_map.mp hx
  exact ready p h

end Laser.Entry.Serial
