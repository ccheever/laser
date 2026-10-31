import SDscan.ImageCheck

/-! [observed] Decode every distinct changed word using the pinned ISA.
-- @ref LLP 0002.003#34-producers — quote candidates, then check decoding and complete changed-word coverage in the kernel.
-/
namespace SDscan.DecodeCheck
open Validator Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

syntax (name := dscanDecodes) "dscan_decodes%" : term
open Meta Elab Term in
@[term_elab dscanDecodes] unsafe def elabDscanDecodes : TermElab := fun _ _ => do
  -- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — decode the same tracked export as the whole-image pin.
  let data := ImageCheck.bytes (ImageCheck.staged.toList.flatMap Array.toList)
  unless data.size == 24420 do throwError "wrong target byte extent"
  let mut words : Array (BitVec 32) := #[]
  for i in [:6105] do
    if changedAt 0 i || changedAt 1 i || changedAt 2 i || changedAt 3 i then
      let word := BitVec.ofNat 32 ((List.range 4).foldl (fun n j =>
        n+(data[4*i+j]!).toNat*2^(8*j)) 0)
      unless words.contains word do words := words.push word
  let decoded ← words.mapM fun word => do
    match Arm64.decode word with
    | some instruction => pure (word,instruction)
    | none => throwError "changed word cannot decode"
  return toExpr decoded

def table : Array (BitVec 32 × Arm64.Instr) := dscan_decodes%

theorem count : table.size = 80 := by decide +kernel
theorem checked : table.all (fun pair => decide (Arm64.decode pair.1 = some pair.2)) = true := by decide +kernel

def changed (index : Nat) : Bool := (List.finRange 4).any fun cut => changedAt cut index

theorem covered : (List.range 6105).all (fun index => !changed index ||
    table.any (fun pair => pair.1 == WordTransport.wordAt 4 index)) = true := by decide +kernel

#print axioms checked
#print axioms covered
end SDscan.DecodeCheck
