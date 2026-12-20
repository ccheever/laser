-- @ref LLP 0049.017.014#carrying-a-vector-result
import Lanes

-- Concrete execution of the admitted vector operations.
-- Q registers have four u32 lanes. The shared register file and
-- addresses are 64-bit words. No lane terms are used in execution.
namespace VectorStep
open Route Lanes

abbrev Memory := Word → Word
abbrev Quad := Fin 4 → Word
structure State where
  gpr : Regs
  vec : Nat → Quad
  -- Low addresses of the paired 16-byte loads, latest first.
  reads : List Word

def cell (base : Word) (i : Nat) := base + BitVec.ofNat 64 i * 4

def fetch (m : Memory) (base : Word) (i : Nat) : Quad :=
  fun k => low (m (cell base (i+k.val)))

def concrete (m : Memory) (s : State) : Lanes.Op → State
  | .loadPair d e a off =>
    let base := s.gpr a
    let q := assign (assign s.vec d (fetch m base off)) e (fetch m base (off+4))
    {s with vec := q, reads := cell base off :: s.reads}
  | .merge k d a b =>
    {s with vec := assign s.vec d (fun i => pick k (s.vec a i) (s.vec b i))}
  | .reduce k d a =>
    let q := s.vec a
    let x := pick k (pick k (q 0) (q 1)) (pick k (q 2) (q 3))
    {s with vec := assign s.vec d (fun i => if i.val == 0 then x else 0)}
  | .copy d a => {s with gpr := assign s.gpr d (low (s.vec a 0))}

def execute (m : Memory) : List Nat → State → Option State
  | [],s => some s
  | w::ws,s => do execute m ws (concrete m s (← Lanes.decode w))

def input (m : Memory) (p : Word) (v : Values) : Values :=
  fun i => if i < 128 then v i else m (cell p (i-128))

def value (v : Values) (q : Vec) : Quad := fun i => (q i.val).eval v

def realize (m : Memory) (p : Word) (r : Regs) (v : Values) (f : File) : State :=
  let source := input m p v
  ⟨fun i => scalar source f i (r i),
   fun d => value source (f.q d), f.chunks.map (cell p)⟩

theorem gather (m : Memory) (p : Word) (v : Values) (off : Nat) :
    value (input m p v) (cells off) = fetch m p off := by
  funext i
  simp only [value,cells,Expr.eval,input,fetch]
  rw [ite_eq_right (by omega),show 128+off+i.val-128 = off+i.val by omega]

theorem map_assign (v : Values) (f : Nat → Vec) (d : Nat) (q : Vec) :
    (fun i => value v (assign f d q i)) = assign (fun i => value v (f i)) d (value v q) := by
  funext i
  simp only [assign]
  split <;> rfl

theorem narrow (v : Values) (e : Expr) : low (e.eval v) = e.eval v := by
  induction e with
  | zero => rfl
  | input i => simp [Expr.eval,low]
  | pair k a b left right =>
    cases k <;> simp only [Expr.eval,pick] <;> split <;> assumption

theorem simulate {n : Nat} {op : Lanes.Op} {f g : File} (checked : step n f op = some g)
    (m : Memory) (r : Regs) (v : Values) :
    concrete m (realize m (r n) r v f) op = realize m (r n) r v g := by
  cases op with
  | loadPair d e a off =>
    simp [step,guard] at checked
    split at checked
    case isFalse => cases checked
    next good =>
      obtain ⟨eq,h⟩ := good
      cases checked
      subst a
      simp only [concrete,realize,scalar,h,List.map_cons,map_assign,gather]
  | merge k d a b =>
    cases checked
    simp only [concrete,realize,map_assign]
    rfl
  | reduce k d a =>
    cases checked
    simp only [concrete,realize,map_assign]
    congr 2
    funext i
    simp only [value]
    split <;> rfl
  | copy d a =>
    cases checked
    simp only [concrete,realize]
    congr 1
    funext i
    simp only [scalar,assign]
    split
    · exact narrow _ _
    · rfl

theorem replay {n : Nat} {ws : List Nat} {f g : File}
    (checked : run n ws f = some g) (m : Memory) (r : Regs) (v : Values) :
    execute m ws (realize m (r n) r v f) = some (realize m (r n) r v g) := by
  induction ws generalizing f with
  | nil => cases checked; rfl
  | cons w ws ih =>
    cases op : Lanes.decode w with
    | none => simp [Lanes.run,op] at checked
    | some ins =>
      cases st : step n f ins with
      | none => simp [Lanes.run,op,st] at checked
      | some t =>
        simp [Lanes.run,op,st] at checked
        simp [execute,op,simulate st,ih checked]

end VectorStep
