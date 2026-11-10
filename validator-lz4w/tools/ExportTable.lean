import Validator.Arm64.Decode

/-! [observed] Candidate producer only. Image.decoded_eq checks its output.
-- @ref LLP 0010.002#2-choices — compiled evaluation never supplies a proof.
-/
def main (args : List String) : IO Unit := do
  let text ← IO.FS.readFile args.head!
  for line in text.splitOn "\n" do
    unless line.isEmpty do
      let word := BitVec.ofNat 32 line.toNat!
      let some instr := Validator.Arm64.decode word
        | throw (IO.userError s!"undecodable word: {line}")
      IO.println (reprStr instr)
