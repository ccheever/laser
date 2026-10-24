import ShallowProgram
open Laser
def goal : Prop := ∀ fuel,
  (Shallow.entry params_g [.int .i53 3] (source_g fuel)).1 ≠ .error (.trap .overflow)
