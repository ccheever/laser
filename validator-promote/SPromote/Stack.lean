import SPromote.Context

/-!
[inferred] Suspended call sites come from the fixed return-matched context
tree. Their spill initialization remains required through nested callees.
-- @ref LLP 0002.003#118-s4-the-route — retain every suspended caller's initialized spill words.
-/
namespace SPromote.Stack

inductive Suspended : Nat → Nat → Nat → Prop where
  | parent (context parent call : Nat)
      (selected : (Context.frame context).parent = some (parent,call)) : Suspended context parent call
  | older (context current site parent call : Nat)
      (selected : (Context.frame context).parent = some (current,site))
      (rest : Suspended current parent call) : Suspended context parent call

theorem root (context : Nat) (empty : (Context.frame context).parent = none) :
    ∀ parent call, ¬ Suspended context parent call := by
  intro parent call path
  cases path <;> simp_all

end SPromote.Stack
