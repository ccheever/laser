import ShallowProgram
open Laser

def goal : Prop := ∀ (fuel : Nat), source_never fuel = source_never fuel
