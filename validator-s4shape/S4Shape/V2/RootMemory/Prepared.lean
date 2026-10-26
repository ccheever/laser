import S4Shape.V2.RootMemory.Assembly
import S4Shape.V2.EntryShape

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — successful canonical entry already supplies the missing root task condition.
namespace S4Shape.V2.RootMemory
open Validator Showcase.FragmentV1
set_option maxHeartbeats 400000

theorem start_tasks (p : Program) (name : Name) (fn : Function)
    (inputs : List (Name × Value)) (buffers : List Buffer) (m : Mem)
    (initialized : Addr → Bool) (d : Config)
    (lookup : p.function name = .ok fn)
    (success : start p name inputs buffers m initialized = .ok d) :
    d.todo = [.stmt fn.body] ∧ d.callers = [] := by
  unfold start at success
  rw [lookup] at success
  simp only [Bind.bind, Except.bind] at success
  split at success
  · contradiction
  · split at success
    · contradiction
    · split at success
      · contradiction
      · split at success
        · contradiction
        · cases success
          exact ⟨rfl, rfl⟩

theorem entry_start_tasks (p : Program) (fn : Function) (a : EntryInput) (m : Mem) (d : Config)
    (lookup : p.function p.entry.function = .ok fn)
    (success : entryStart p a m = .ok d) : d.todo = [.stmt fn.body] ∧ d.callers = [] := by
  unfold entryStart startChecked at success
  cases checked : p.validate <;> simp only [checked, Bind.bind, Except.bind] at success
  case error => contradiction
  case ok =>
    exact start_tasks p p.entry.function fn _ _ _ _ d lookup success

theorem variant_entry_prepared (a : EntryInput) (m : Mem) (d : Config)
    (success : entryStart shapeProgram a m = .ok d) : Prepared d :=
  (entry_start_tasks shapeProgram shapeRoot a m d
    (by rw [entry_eq]; exact root_exact) success).1

#print axioms start_tasks
#print axioms entry_start_tasks
#print axioms variant_entry_prepared
end S4Shape.V2.RootMemory
