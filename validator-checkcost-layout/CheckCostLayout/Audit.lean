import CheckCostLayout
import Lean

-- [observed] Compare stored expressions, not pretty-printed or normalized types.
-- @ref LLP 0010.002#2-choices — every replaced statement must be identical.
open Lean Meta
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

run_meta do
  let env ← getEnv
  let mut constants : Std.HashMap String ConstantInfo := {}
  for (n, ci) in env.constants.map₁.toList do
    constants := constants.insert n.toString ci
  let mut pairs : Array (String × String) := #[]
  for (n, ci) in env.constants.map₁.toList do
    let some idx := env.getModuleIdxFor? n | continue
    let m := env.header.moduleNames[idx.toNat]!.toString
    let isBlock := m.startsWith "Layout.Dscan.SliceG.Blocks"
    unless isBlock || m == "Layout.Dscan.SliceG.PartitionChecks" do continue
    unless !ci.isUnsafe && !ci.isPartial do throwError "unexpected unsafe original {n}"
    let suffix := (n.toString.drop "Layout.Dscan.SliceG.".length).toString
    let replacement := if isBlock then
      "CheckCostLayout.Blocks." ++
        (if suffix.endsWith "._proof_1" then
          (suffix.dropEnd "._proof_1".length).toString ++ "_decision" else suffix)
      else if ["blocks_positive._proof_1", "order_positions._proof_1",
          "positions_order._proof_1", "new_chain._proof_1"].contains suffix then
        "CheckCostLayout.PartitionProofs." ++
          (suffix.dropEnd "._proof_1".length).toString ++ "_decision"
      else "CheckCostLayout.Partitions." ++ suffix
    let some new := constants[replacement]? | throwError "missing replacement {replacement}"
    unless ci.type == new.type && ci.levelParams == new.levelParams do
      throwError "statement differs: {n} -> {replacement}"
    pairs := pairs.push (n.toString, replacement)
  unless pairs.size == 1927 do throwError "expected 1927 original units, got {pairs.size}"
  let replaced := pairs.foldl (fun s p => s.insert p.1 ()) ({} : Std.HashMap String Unit)
  let mut safeCount : Nat := 0
  for (n, ci) in env.constants.map₁.toList do
    let some idx := env.getModuleIdxFor? n | continue
    let m := env.header.moduleNames[idx.toNat]!.toString
    unless m.startsWith "CheckCostLayout" && !ci.isUnsafe && !ci.isPartial do continue
    safeCount := safeCount + 1
    for dep in ci.getUsedConstantsAsSet do
      if replaced.contains dep.toString then
        throwError "replacement refers to a replaced original proof: {n} -> {dep}"
    for ax in ← collectAxioms n do
      unless [``propext, ``Classical.choice, ``Quot.sound].contains ax do
        throwError "nonstandard axiom: {n} -> {ax}"
  let sorted := pairs.qsort (fun a b => a.1 < b.1)
  IO.FS.writeFile "../raw/ck1l/statement-pairs.tsv"
    (String.join (sorted.toList.map (fun (a,b) => a ++ "\t" ++ b ++ "\n")))
  logInfo m!"IDENTICAL_STATEMENTS {pairs.size}; SAFE_NEW_CONSTANTS {safeCount}; STANDARD_AXIOMS_ONLY"
