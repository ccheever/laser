import SShape.Split.Control.MemoryOps

/-! [inferred] Live data follows actual memory instructions. Only an ordinary
loaded register needs byte equality; LR instead uses its separate origin.
-- @ref LLP 0002.003#34-producers — transfer live load/store results independently of saved links.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem load_data (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (normal : Normal run index source target) (ordinary : ordinary index = true)
    (size : Arm64.Size) (rt rn : Fin 31) (mode : Address)
    (plain : STune.Split.Control.plainMode mode) (scalar : size ≠ .q)
    (actual : Certificate.source index = .memory true size (Recipe.reg rt) (Recipe.reg rn) mode)
    (values : rt.val ≠ 30 →
      source.machine.mem.readLE (Arm64.address source.machine (Recipe.reg rn) mode).1 size.bytes =
        target.machine.mem.readLE (Arm64.address target.machine (Recipe.reg rn) mode).1 size.bytes) :
    Agree (live (index+1))
      (Word.exec (.memory true size (Recipe.reg rt) (Recipe.reg rn) mode) source).machine
      (Word.exec (.memory true size (Recipe.reg rt) (Recipe.reg rn) mode) target).machine := by
  have successor := memory_successor index normal.bound ordinary true size _ _ mode actual
  constructor
  · intro q member
    change (Arm64.exec (.memory true size (Recipe.reg rt) (Recipe.reg rn) mode) source.machine).x q = (Arm64.exec (.memory true size (Recipe.reg rt) (Recipe.reg rn) mode) target.machine).x q
    rw [load_register source.machine size rt rn mode plain scalar q,
      load_register target.machine size rt rn mode plain scalar q]
    by_cases written : q.val = rt.val
    · rw [if_pos written,if_pos written]
      have key := live_key (index+1) successor.1 q.val member
      have notLink : rt.val ≠ 30 := by have := q.isLt; omega
      exact congrArg (fun value => value.setWidth 64) (values notLink)
    · rw [if_neg written,if_neg written]
      exact normal.data.1 q (checked_carried index normal.bound _ successor.2 q.val member
        (load_not_written index ordinary size rt rn mode actual q.val written))
  · intro member
    change (Arm64.exec (.memory true size (Recipe.reg rt) (Recipe.reg rn) mode) source.machine).flags = (Arm64.exec (.memory true size (Recipe.reg rt) (Recipe.reg rn) mode) target.machine).flags
    rw [memory_flags source.machine true size rt rn mode plain,memory_flags target.machine true size rt rn mode plain]
    have different : 32 ≠ rt.val := by have := rt.isLt; omega
    exact normal.data.2 (checked_carried index normal.bound _ successor.2 32 member
      (load_not_written index ordinary size rt rn mode actual 32 different))

 theorem store_data (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (normal : Normal run index source target) (ordinary : ordinary index = true)
    (size : Arm64.Size) (rt rn : Fin 31) (mode : Address)
    (plain : STune.Split.Control.plainMode mode) (scalar : size ≠ .q)
    (actual : Certificate.source index = .memory false size (Recipe.reg rt) (Recipe.reg rn) mode) :
    Agree (live (index+1))
      (Word.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) source).machine
      (Word.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) target).machine := by
  have successor := memory_successor index normal.bound ordinary false size _ _ mode actual
  constructor
  · intro q member
    change (Arm64.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) source.machine).x q = (Arm64.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) target.machine).x q
    rw [store_register source.machine size rt rn mode plain scalar q,
      store_register target.machine size rt rn mode plain scalar q]
    exact normal.data.1 q (checked_carried index normal.bound _ successor.2 q.val member
      (store_not_written index ordinary size rt rn mode actual q.val (by have := q.isLt; omega)))
  · intro member
    change (Arm64.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) source.machine).flags = (Arm64.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) target.machine).flags
    rw [memory_flags source.machine false size rt rn mode plain,memory_flags target.machine false size rt rn mode plain]
    exact normal.data.2 (checked_carried index normal.bound _ successor.2 32 member
      (store_not_written index ordinary size rt rn mode actual 32 (by decide)))

end SShape.Split.Control
