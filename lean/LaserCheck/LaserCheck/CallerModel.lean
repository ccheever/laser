import LaserCheck.ValueModel

-- @ref LLP 0049.002#composing-the-caller — one editable parent and
-- u64 scalars. Offsets are in elements relative to the parent.
namespace Laser.Values.Caller

structure Window where
  start : Nat
  len : Nat
  deriving DecidableEq, BEq, Repr

inductive Route where
  | stop (answer : Word)
  | enter (views : List Window)
  | trap
  deriving DecidableEq, BEq, Repr

structure State where
  scalar : Nat → Nat
  view : Nat → Window

inductive Step where
  | more (s : State)
  | done (r : Route)

abbrev Cmd := State → Step
abbrev Expr := State → Nat
abbrev Test := State → Bool
abbrev Dispatch := Nat → File → Route

def lit (n : Nat) : Expr := fun _ => n
def get (i : Nat) : Expr := fun s => s.scalar i
def len (i : Nat) : Expr := fun s => (s.view i).len
def low (e : Expr) : Expr := fun s => e s % 2^32
def lt (a b : Expr) : Test := fun s => decide (a s < b s)
def eq (a b : Expr) : Test := fun s => decide (a s = b s)
def set (i : Nat) (e : Expr) : Cmd := fun s =>
  .more {s with scalar := fun j => if j = i then e s else s.scalar j}
def bind (s : State) (i : Nat) (w : Window) : Step :=
  .more {s with view := fun j => if j = i then w else s.view j}
def alias (dst src : Nat) : Cmd := fun s => bind s dst (s.view src)

def project (tail : Bool) (dst src : Nat) (index : Expr) : Cmd := fun s =>
  let k := index s
  let v := s.view src
  if k ≤ v.len then
    bind s dst (if tail then ⟨v.start+k, v.len-k⟩ else ⟨v.start,k⟩)
  else .done .trap

def branch (p : Test) (yes no : Cmd) : Cmd := fun s => if p s then yes s else no s
def stop (e : Expr) : Cmd := fun s => .done (.stop (word (e s)))
def enter (args : List Nat) : Cmd := fun s => .done (.enter (args.map s.view))

def seq : List Cmd → Cmd
  | [] => .more
  | c::cs => fun s => match c s with
    | .more t => seq cs t
    | .done r => .done r

-- Slot 0 is the parent. Scalar arguments occupy slots 1 through m.
def dispatch (m : Nat) (body : Cmd) : Dispatch := fun n x =>
  let s : State := ⟨fun i => if 0 < i ∧ i ≤ m then (x i).toNat else 0,
                     fun i => if i = 0 then ⟨0,n⟩ else ⟨0,0⟩⟩
  match body s with
  | .more _ => .trap
  | .done r => r

def args (v : Arg) (vs : List Window) : Args := fun i =>
  let w := vs.getD i ⟨0,0⟩
  ⟨v.addr w.start, w.len, 0⟩

def separate (a b : Window) : Prop :=
  a.len = 0 ∨ b.len = 0 ∨ a.start+a.len ≤ b.start ∨ b.start+b.len ≤ a.start

def accepts (modes : List Mode) (n : Nat) : Route → Prop
  | .trap => False
  | .stop _ => True
  | .enter vs =>
    modes = List.replicate vs.length .edit ∧ vs ≠ [] ∧
    (∀ w ∈ vs, w.start+w.len ≤ n) ∧ vs.Pairwise separate

def returns (p : Problem) (v : Arg) (h : Heap) : Route → K.Result
  | .trap => .trap
  | .stop r => .done r h
  | .enter vs =>
    let a := args v vs
    p.source ⟨a,fun i => (a i).value,h⟩

def meets (p : Problem) (code : List Arm.Op) (v : Arg) (h : Heap)
    (x : File) (flag : Bool) (want : K.Result) : Route → Prop
  | .trap => False
  | .stop r => want = .done r h
  | .enter vs =>
    let a := args v vs
    Arm.meets code (allowed p.modes a) p.output want (budget p.modes a) (.target 0)
      ⟨p.entry.foldl (load a) x,h,flag,.outside,.unknown,True⟩

def Reaches (f : Dispatch) :=
  ∃ n x vs, n < 2^32 ∧ f n x = .enter vs

def Routes (f spec : Dispatch) :=
  ∀ n, n < 2^32 → ∀ x, f n x = spec n x

def Admits (modes : List Mode) (f : Dispatch) :=
  ∀ n, n < 2^32 → ∀ x, accepts modes n (f n x)

def Supplies (f : Dispatch) (pre : Args → Prop) :=
  ∀ (v : Arg), v.valid → ∀ x vs, f v.len x = .enter vs → pre (args v vs)

def Connected (p : Problem) (f spec : Dispatch) :=
  Routes f spec ∧ Reaches f ∧ Admits p.modes f ∧ p.layout ∧
    ∃ code, Arm.decode p.words = some code ∧
      ∀ (v : Arg), v.valid → ∀ (scalars : File) (h : Heap) (x : File) (flag : Bool),
        meets p code v h x flag (returns p v h (spec v.len scalars)) (f v.len scalars)

end Laser.Values.Caller

namespace Laser.Values.Caller

theorem member {m : List Mode} {vs : List Window} {n i : Nat}
    (ok : accepts m n (.enter vs)) (hi : view m i) : vs.getD i ⟨0,0⟩ ∈ vs := by
  obtain ⟨rfl,_⟩ := ok
  have bound : i < vs.length := by
    apply Classical.byContradiction
    intro bad
    simp [view,List.getElem?_eq_none (show (List.replicate vs.length Mode.edit).length ≤ i
      by simpa using Nat.le_of_not_lt bad)] at hi
  simp [List.getD, bound]

theorem ready {m vs} {v : Arg} (hv : v.valid)
    (ok : accepts m v.len (.enter vs)) : inputs m .all (args v vs) := by
  refine ⟨?_, by simp⟩
  intro i h
  have size := ok.2.2.1 _ (member ok h)
  simp only [args, Arg.valid, Arg.addr] at *
  omega

-- Permissions remain at the callee extents. Every permitted access is
-- also inside the parent. The converse would be too weak for clipping.
theorem contained {m vs} {v : Arg} {write : Bool} {addr : Nat}
    (ok : accepts m v.len (.enter vs)) (access : allowed m (args v vs) write addr) :
    ∃ k, k < v.len ∧ addr = v.addr k := by
  obtain ⟨i,j,mode,lt,rfl⟩ := access
  have hi : view m i := mode.imp_right And.right
  have bound := ok.2.2.1 _ (member ok hi)
  refine ⟨(vs.getD i ⟨0,0⟩).start+j,?_,?_⟩
  · simp only [args] at lt
    omega
  · simp only [args, Arg.addr]
    omega

theorem compose {p : Problem} {pre f spec}
    (body : ClaimWhere p pre) (same : Routes f spec) (live : Reaches spec)
    (safe : Admits p.modes spec) (supplied : Supplies spec pre) :
    Connected p f spec := by
  obtain ⟨layout,code,decoded,inner⟩ := body
  refine ⟨same,?_,?_,layout,code,decoded,?_⟩
  · obtain ⟨n,x,vs,h,r⟩ := live
    exact ⟨n,x,vs,h,(same n h x).trans r⟩
  · intro n h x
    rw [same n h x]
    exact safe n h x
  · intro v hv scalars h x flag
    rw [same _ hv.1]
    cases route : spec v.len scalars with
    | trap =>
        have ok := safe v.len hv.1 scalars
        rw [route] at ok
        exact False.elim ok
    | stop _ => rfl
    | enter vs => exact inner _ (supplied v hv _ _ route) h x flag

end Laser.Values.Caller
