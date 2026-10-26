import S4Shape.Callee.InternalInstances

-- @ref LLP 0002.003#118-s4-the-route — change only the continuation when adapting local replay to the root boundary.
namespace S4Shape.Callee.LiteWire
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

def entryPair_todo (e : EntryPair fn vn visible c d) (left right : List Task) :
    EntryPair fn vn visible {c with todo := left} {d with todo := right} := by
  have cells := e.cells
  cases cells
  cases e
  constructor <;> first | assumption | (constructor <;> assumption)

theorem access_safe_take (path : Steps p n c t) (bound : n ≤ fuel)
    (safe : AccessSafe p a fuel c) : AccessSafe p a n c := by
  induction path generalizing fuel with
  | refl => trivial
  | cons first rest ih =>
    cases fuel with
    | zero => omega
    | succ fuel =>
      simp only [AccessSafe,first] at safe ⊢
      exact ⟨safe.1,ih (by omega) safe.2⟩

end S4Shape.Callee.LiteWire
