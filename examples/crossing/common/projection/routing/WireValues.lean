-- @ref LLP 0049.017.014#chunk-contracts
import O2.Edges

-- Symbolic values at a machine cut. Keep only the carry component of
-- input flags. Unsupported flag consumers must fail projection.
namespace Wires
open O2.ISA

inductive V where
  | input (i : R)
  | carry
  | one
  | word (x : V)
  | minus (x y : V)
  | select (l r yes no : V)
  deriving DecidableEq

def V.eval (s : K) : V → U
  | .input i => s.x i
  | .carry => if s.flags.c then 1 else 0
  | .one => 1
  | .word x => narrow (x.eval s)
  | .minus x y => widen (low (x.eval s) - low (y.eval s))
  | .select l r a b =>
    if (low (l.eval s)).toNat < (low (r.eval s)).toNat then a.eval s else b.eval s

def cut : V → V
  | .word x => .word x
  | .minus x y => .minus x y
  | x => .word x

theorem cutValue (s : K) (x : V) : (cut x).eval s = narrow (x.eval s) := by
  cases x <;> first | rfl | simp only [cut,V.eval,narrow,lowWiden]

structure State where
  reg : R → V
  l : V
  r : V

def start : State := ⟨.input,.carry,.one⟩
def State.test (q : State) (s : K) :=
  (low (q.l.eval s)).toNat < (low (q.r.eval s)).toNat
instance (q : State) (s : K) : Decidable (q.test s) := by unfold State.test; infer_instance

def pick (q : State) (a b : V) := if a = b then a else V.select q.l q.r a b

theorem chosen (s : K) (q : State) (a b : V) :
    (pick q a b).eval s = if q.test s then a.eval s else b.eval s := by
  unfold pick
  split
  · next eq => rw [eq,ite_self]
  rfl

def State.put (q : State) (d : R) (x : V) :=
  {q with reg := fun i => if i = d then x else q.reg i}

structure Models (s : K) (q : State) (t : K) : Prop where
  regs : ∀ i, (q.reg i).eval s = t.x i
  flag : (!t.flags.c) = true ↔ q.test s
  stack : t.sp = s.sp
  same : t.mem = s.mem

theorem initial (s : K) : Models s start s := by
  refine ⟨fun _ => rfl,?_,rfl,rfl⟩
  unfold State.test
  simp only [start,V.eval]
  cases s.flags.c <;> decide

variable {s t : K} {q : State}

theorem Models.put (h : Models s q t) (i : R) (v : V) :
    Models s (q.put i v) (t.set i (v.eval s)) := by
  refine ⟨?_,h.flag,h.stack,h.same⟩
  intro j
  by_cases eq : j = i
  · subst j; simp [State.put,K.set,K.x,Arm64.RegFile.write,Arm64.RegFile.read]
  simpa [State.put,eq,K.set,K.x,Arm64.RegFile.write,Arm64.RegFile.read] using h.regs j

def State.compare (q : State) (i j : R) := {q with l := q.reg i, r := q.reg j}

theorem Models.compare (h : Models s q t) (i j : R) :
    Models s (q.compare i j) (t.compare (t.w i) (t.w j)) := by
  refine ⟨h.regs,?_,h.stack,h.same⟩
  simp [State.test,State.compare,K.compare,diffC,h.regs,K.w]

end Wires
