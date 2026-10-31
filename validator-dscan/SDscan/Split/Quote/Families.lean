import SDscan.Split.Quote.VectorLive

/-! [observed] The actual predecessor uses only these supported instruction
families. This finite structural check says nothing about dynamic operands.
-- @ref LLP 0002.003#34-producers — partition the exact source instruction stream.
-/
namespace SDscan.Split.Quote.Families
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def accepted (i : Instr) : Bool := SPromote.PureSound.supported i || control i || vectorControl i || match i with
  | .memory _ _ _ _ (.offset _) | .memory _ _ _ _ (.reg ..) | .adr .. => true
  | _ => false

def chunk (c : Nat) : Bool := (List.range (min 64 (4359-64*c))).all (fun j => accepted (Dead.code (64*c+j)))

#eval IO.println s!"Unsupported quote continuation families: {((List.range 4359).filter (fun i => !accepted (Dead.code i)))}"

theorem checked : ∀ c : Fin 69, chunk c.val = true := by decide +kernel

#print axioms checked
end SDscan.Split.Quote.Families
