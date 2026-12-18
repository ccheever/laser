-- @ref LLP 0049.017.009.000#binding-boundary-after-review
structure Site where
  sourceModule : List Nat
  sourceName : List Nat
  targetModule : List Nat
  targetName : List Nat
  dst : Nat
  args : List K.Slot

abbrev Operation := Nat → List K.Arg → Heap → Option K.Result

def openCall (op : Operation) (fuel dst : Nat) (slots : List K.Slot) : K.Cmd :=
  fun s => K.resume s dst (op fuel (slots.map (K.Slot.argument s)) s.heap)
