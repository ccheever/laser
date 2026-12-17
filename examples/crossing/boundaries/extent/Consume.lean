-- @ref LLP 0049.012.005#revision — read an unchanged interval of
-- logical memory, then compare all four emitter branch decisions.
namespace Laser.Machine.Caller.Ibex

structure Row where
  a : Word
  b : Word
  c : Word
  d : Word

def store (r : Row) := [r.a,r.b,r.c,r.d]

def borrow (before : List Word) (r : Row) (after : List Word) :=
  (((before ++ store r) ++ after).drop before.length).take 4

theorem read_row (before : List Word) (r : Row) (after : List Word) :
    borrow before r after = [r.a,r.b,r.c,r.d] := by
  simp [borrow, List.append_assoc, store]

theorem extent (before : List Word) (r : Row) (after : List Word) :
    (borrow before r after).length = 4 := by rw [read_row]; rfl

-- The shipping expression is a left-associated OR followed by a zero test.
def empty (r : Row) := decide ((((r.a ||| r.b) ||| r.c) ||| r.d) = 0)

abbrev result := Fixed.M_read.F_cleared.N4.result

theorem predicate (before : List Word) (r : Row) (after : List Word) :
    (result (borrow before r after) (extent before r after) != 0) = empty r := by
  have h : Current.M_read.F_cleared 0 (borrow before r after) =
      some (result (borrow before r after) (extent before r after)) :=
    Fixed.M_read.F_cleared.N4.total _ _ 0
  have rhs : Current.M_read.F_cleared 0 (borrow before r after) =
      some (if r.a = 0 ∧ r.b = 0 ∧ r.c = 0 ∧ r.d = 0 then 1 else 0) := by
    rw [read_row, exactly_empty]
  rw [Option.some.inj (h.symm.trans rhs)]
  clear h rhs
  simp [empty, BitVec.or_eq_zero_iff, and_assoc]
  split <;> rename_i cond <;> simp [cond]
  exact fun a b c d => cond ⟨a, b, c, d⟩

abbrev Decisions := Bool × Bool × Bool × Bool

-- Caller conditions in source order (spill, reload, entry, throw).
def original (r : Row) (frame handlers : Bool) : Decisions :=
  (!frame && !empty r, frame || empty r, !empty r, handlers && !empty r)

def changed (q frame handlers : Bool) : Decisions :=
  (!frame && !q, frame || q, !q, handlers && !q)

theorem emit_branch {α : Type} (before : List Word) (r : Row) (after : List Word)
    (frame handlers : Bool) (observe : Decisions → α) (fuel : Nat) :
    (Current.M_read.F_cleared fuel (borrow before r after)).map
        (fun v => observe (changed (v != 0) frame handlers)) =
      some (observe (original r frame handlers)) ∧
    observe (changed (result (borrow before r after) (extent before r after) != 0)
      frame handlers) = observe (original r frame handlers) := by
  have eq := predicate before r after
  unfold Current.M_read.F_cleared
  rw [Fixed.M_read.F_cleared.N4.consume _ (extent before r after)]
  rw [eq]
  exact ⟨rfl, rfl⟩

#print axioms read_row
#print axioms predicate
#print axioms emit_branch
end Laser.Machine.Caller.Ibex
