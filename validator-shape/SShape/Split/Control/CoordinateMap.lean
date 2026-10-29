import SShape.Run

/-! [inferred] Physical word placement and source-trace macro boundaries
coincide except at the two interior guarded-newline emission entries.
-- @ref LLP 0002.003#34-producers — distinguish actual execution boundaries from the physical shrinking map.
-/
namespace SShape.Split.Control

def coordinate (index : Nat) : Nat :=
  if index = 80 then Certificate.point 76+2
  else if index = 88 then Certificate.point 76+6
  else Certificate.point index

end SShape.Split.Control
