import SClean.PureStatements

/-! [inferred] Small total functor laws used in IR control transport.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve exact errors and successful continuations.
-/
namespace SClean.ExceptTransport

theorem map_bind (action : Except ε α) (next : α → Except ε β) (project : β → γ) :
    (action >>= next).map project = (action >>= fun value => (next value).map project) := by cases action <;> rfl

theorem map_if (condition : Prop) [Decidable condition] (left right : Except ε α) (project : α → β) :
    (if condition then left else right).map project = if condition then left.map project else right.map project := by
  split <;> rfl
end SClean.ExceptTransport
