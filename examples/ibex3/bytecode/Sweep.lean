-- @ref LLP 0046.041#checks — independent model of the two schedules
-- in sweep.py. Assumes the ABI, initialized disjoint edits, valid
-- row lengths, and the architectural meaning of the encodings below.
-- Rows are listed in visitation order, starting next to the end cursors.
import Lean

namespace Ibex.Sweep

abbrev Q := BitVec 128
abbrev Row := Q × Q
abbrev State := Row × Row
structure Columns where
  defs : Row
  uses : Row
  incoming : Row
  after : Row

-- Mathematical transfer. Covers arbitrary previous after and accumulator.
def transfer (s : State) (c : Columns) : State × Columns :=
  let m := (s.1.1 &&& ~~~c.defs.1, s.1.2 &&& ~~~c.defs.2)
  let p := (m.1 ||| c.uses.1, m.2 ||| c.uses.2)
  let d := (s.2.1 ||| (m.1 ^^^ c.after.1), s.2.2 ||| (m.2 ^^^ c.after.2))
  ((p,d), { c with incoming := p, after := m })

def spec (s : State) : List Columns → State × List Columns
  | [] => (s, [])
  | c :: cs =>
    let (next, out) := transfer s c
    let (last, rest) := spec next cs
    (last, out :: rest)

-- The only permitted memory operations here advance by one whole row
-- before access, or address a row whose cursor has already advanced.
inductive Op where
  | load (a b base : Nat) (advance : Bool)
  | store (a b base : Nat) (advance : Bool)
  | sub (base : Nat)
  | bic (dst a b : Nat)
  | orr (dst a b : Nat)
  | eor (dst a b : Nat)
  | dec (flags : Bool)

open Op

def standard : List Op :=
  [load 4 5 0 true, load 6 7 1 true,
   bic 4 0 4, bic 5 1 5, orr 0 4 6, orr 1 5 7,
   load 6 7 3 true, store 0 1 2 true, eor 6 4 6, eor 7 5 7,
   store 4 5 3 false, orr 2 2 6, orr 3 3 7, dec true]

def second : List Op :=
  [load 18 19 1 true, dec false, sub 0, load 16 17 0 false,
   bic 16 0 16, bic 17 1 17, orr 0 16 18, orr 1 17 19,
   load 18 19 3 true, store 0 1 2 true, eor 18 16 18, eor 19 17 19,
   store 16 17 3 false, orr 2 2 18, orr 3 3 19]

def encode : Op → Nat
  | load a b x pre => (if pre then 0xadff0000 else 0xad400000) + 1024*b + 32*x + a
  | store a b x pre => (if pre then 0xadbf0000 else 0xad000000) + 1024*b + 32*x + a
  | sub x => 0xd1008000 + 33*x
  | bic d a b => 0x4e601c00 + 65536*b + 32*a + d
  | orr d a b => 0x4ea01c00 + 65536*b + 32*a + d
  | eor d a b => 0x6e201c00 + 65536*b + 32*a + d
  | dec flags => if flags then 0xf1000484 else 0xd1000484

-- CBZ x4 to RET. The backward edge uses the decremented count,
-- either as the Z bit (B.NE) or directly (CBNZ x4).
def code (ops : List Op) (flags : Bool) : List Nat :=
  let back := (if flags then 0x54000001 else 0xb5000004) + 32*(524288-ops.length)
  (0xb4000004 + 32*(ops.length+2)) :: ops.map encode ++ [back, 0xd65f03c0]

def regs (s : State) (scratch : Nat → Q) : Nat → Q
  | 0 => s.1.1
  | 1 => s.1.2
  | 2 => s.2.1
  | 3 => s.2.2
  | j => scratch j

structure Machine where
  r : Nat → Q
  cells : Columns
  advanced : Nat → Bool
  count : Nat
  zero : Bool
  valid : Bool

def put {α : Type} (r : Nat → α) (j : Nat) (v : α) : Nat → α :=
  fun i => if i = j then v else r i

def update (m : Machine) (x : Nat) (pre : Bool) : Machine :=
  {m with advanced := put m.advanced x true
          valid := m.valid && (m.advanced x != pre) && x < 4}

def Machine.exec (m : Machine) : Op → Machine
  | load a b x pre =>
    let v := match x with
      | 0 => m.cells.defs
      | 1 => m.cells.uses
      | 2 => m.cells.incoming
      | _ => m.cells.after
    {update m x pre with r := put (put m.r a v.1) b v.2}
  | store a b x pre =>
    let v := (m.r a, m.r b)
    let t := update m x pre
    {t with cells := if x == 2 then {m.cells with incoming := v} else {m.cells with after := v}
            valid := t.valid && x >= 2}
  | sub x => update m x true
  | bic d a b => {m with r := put m.r d (m.r a &&& ~~~m.r b)}
  | orr d a b => {m with r := put m.r d (m.r a ||| m.r b)}
  | eor d a b => {m with r := put m.r d (m.r a ^^^ m.r b)}
  | dec flags => {m with count := m.count - 1, zero := if flags then m.count == 1 else m.zero}

def step (ops : List Op) (flags : Bool) (scratch : Nat → Q) (z : Bool)
    (s : State) (c : Columns) (remaining : Nat) :=
  let m := ops.foldl Machine.exec ⟨regs s scratch,c,fun _ => false,remaining+1,z,true⟩
  let ok := m.valid && m.advanced 0 && m.advanced 1 && m.advanced 2 && m.advanced 3
  let branch := if flags then !m.zero else m.count != 0
  let out : State := ((m.r 0,m.r 1),(m.r 2,m.r 3))
  (ok,m.count,branch,(out,m.cells),m.r,m.zero)

def Correct (ops : List Op) (flags : Bool) :=
  ∀ scratch z s c n,
    let t := step ops flags scratch z s c n
    t.1 = true ∧ t.2.1 = n ∧ t.2.2.1 = (n != 0) ∧ t.2.2.2.1 = transfer s c

set_option maxRecDepth 4096
set_option maxHeartbeats 800000
theorem standardStep : Correct standard true := by
  intro scratch z s c n
  dsimp only
  refine ⟨rfl, rfl, ?_, rfl⟩
  change (!(n+1 == 1)) = (n != 0)
  cases n <;> rfl

theorem secondStep : Correct second false := by
  intro scratch z s c n
  exact ⟨rfl,rfl,rfl,rfl⟩

-- Empty input takes the zero-count exit. Refuse any cursor error,
-- missing or extra iteration, or branch inconsistent with the count.
def execute (ops : List Op) (flags : Bool) (scratch : Nat → Q) (z : Bool)
    (s : State) : List Columns → Option (State × List Columns)
  | [] => some (s,[])
  | c :: cs =>
    let (ok,n,branch,(out,row),r,zero) := step ops flags scratch z s c cs.length
    if ok && n == cs.length && branch == (cs.length != 0) then
      (execute ops flags r zero out cs).map (fun (last,rest) => (last,row :: rest))
    else none

theorem complete {ops flags} (h : Correct ops flags) (scratch z s cs) :
    execute ops flags scratch z s cs = some (spec s cs) := by
  induction cs generalizing scratch z s with
  | nil => rfl
  | cons c cs ih =>
    obtain ⟨ok,n,branch,equal⟩ := h scratch z s c cs.length
    simp only [execute, ok, n, branch, equal, beq_self_eq_true, Bool.and_self, ite_true, ih, spec]
    rfl

-- Apply separately to each column. The caller supplies the valid
-- byte extent and the relation between the word bounds and count.
theorem cursor (base lo hi count k : Nat) (span : hi = lo + 4 * count)
    (bound : base + 8 * hi < 2^64) (more : k < count) :
    base + 8 * hi - 32 * k = base + 8 * (lo + 4 * (count - k)) ∧
    base + 8 * hi - 32 * k = (base + 8 * hi - 32 * (k+1)) + 32 ∧
    base + 8 * lo ≤ base + 8 * hi - 32 * (k+1) ∧
    base + 8 * hi - 32 * (k+1) + 32 ≤ base + 8 * hi ∧
    base + 8 * hi - 32 * k < 2^64 ∧
    base + 8 * hi - 32 * count = base + 8 * lo := by
  omega

theorem spec_length (s cs) : (spec s cs).2.length = cs.length := by
  induction cs generalizing s with
  | nil => rfl
  | cons c cs ih => simp [spec, ih]

-- Framing in the list model. After the processed rows, the state
-- feeds the remaining computation and the output already produced
-- stays unchanged.
theorem spec_append (s : State) (done todo : List Columns) :
    spec s (done ++ todo) =
      ((spec (spec s done).1 todo).1, (spec s done).2 ++ (spec (spec s done).1 todo).2) := by
  induction done generalizing s with
  | nil => simp [spec]
  | cons c cs ih => simp [spec, ih]

#print axioms standardStep
#print axioms secondStep
#print axioms complete
end Ibex.Sweep
