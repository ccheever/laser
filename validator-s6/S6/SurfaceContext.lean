import S6.SurfaceExecute

-- @ref LLP 0002.003.001#8-the-s6-pilot — source state updates preserve unrelated named bindings and borrows.
namespace S6.Surface
open Validator.Showcase.FragmentV1
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000

@[simp] theorem read_set_scalar (c : Context) (n : String) (k : IntTy) (v : Value) :
    (c.set n (.scalar k v)).read n = .ok (.scalar k v) := by
  simp [Context.set,Context.read,List.find?,Bind.bind,Except.bind,Pure.pure,Except.pure]

@[simp] theorem read_set_other (c : Context) (n m : String) (v : Val) (different : m ≠ n) :
    (c.set n v).read m = c.read m := by
  have same : (c.locals.filter (·.1 != n)).find? (·.1 == m) = c.locals.find? (·.1 == m) := by
    rw [List.find?_filter]
    congr 1
    funext pair
    by_cases h : pair.1 = m <;> simp [h,different,Ne.symm different]
  simp [Context.set,Context.read,List.find?,show (n == m) = false from beq_eq_false_iff_ne.mpr (Ne.symm different),same]

abbrev SourceInputs (c : Context) (values : List (String × Val)) : Prop :=
  ∀ pair ∈ values, c.read pair.1 = .ok pair.2

/-- A scalar write keeps the inherited parameters without requiring an order on
the private source-local list. -/
theorem source_inputs_set (inputs : SourceInputs c values)
    (scalar : v = Val.scalar kind raw) :
    SourceInputs (c.set name v) ((name,v) :: values.filter (·.1 != name)) := by
  intro pair member
  rcases List.mem_cons.mp member with rfl | member
  · subst v; exact read_set_scalar _ _ _ _
  · obtain ⟨member,different⟩ := List.mem_filter.mp member
    have hd : pair.1 ≠ name := by simpa using different
    rw [read_set_other _ _ _ _ hd]
    exact inputs pair member

end S6.Surface
