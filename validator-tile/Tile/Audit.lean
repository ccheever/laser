import Tile.Examples
import Lean

-- @ref LLP 0010#576-build-plan — [inferred] kernel-checked TC5 items 2 and 3, with an explicit axiom audit on every build.

#print axioms Tile.Binary.ofInt_value
#print axioms Tile.Binary.mul_value
#print axioms Tile.Binary.round32_exact
#print axioms Tile.Binary.round32_value_exact
#print axioms Tile.Q4.scale_word_exact
#print axioms Tile.Q4.half_unpack_exact
#print axioms Tile.Q4.nibble_exact
#print axioms Tile.Q4.half_fits32
#print axioms Tile.Q4.factor_fits32
#print axioms Tile.Q4.product_fits32
#print axioms Tile.Q4.scale_conversion_exact
#print axioms Tile.Q4.product_representable
#print axioms Tile.Q4.dequantization_exact
#print axioms Tile.Q4.implementation_eq_spec
#print axioms Tile.Output.address_injective
#print axioms Tile.Output.owner_address
#print axioms Tile.Output.owner_valid
#print axioms Tile.Output.exactly_one_owner

open Lean Elab Command in
run_cmd do
  if (← getOptions).getBool `debug.skipKernelTC false then
    throwError "kernel type checking is disabled"
  let allowed := #[``propext, ``Classical.choice, ``Quot.sound]
  let env ← getEnv
  let mut declarations : Nat := 0
  let mut theorems : Nat := 0
  for (name, info) in env.checked.get.constants.toList do
    let owner := match env.getModuleIdxFor? name with
      | some i => env.header.moduleNames[i.toNat]!
      | none => env.mainModule
    if owner.getRoot == `Tile then
      declarations := declarations + 1
      if info.type.hasSorry || (info.value? true).any (·.hasSorry) then
        throwError "admission in {name}"
      if let .axiomInfo _ := info then throwError "added axiom {name}"
      for axiomName in ← collectAxioms name do
        unless allowed.contains axiomName do
          throwError "{name} uses nonstandard axiom {axiomName}"
      if let .thmInfo _ := info then theorems := theorems + 1
      if (Compiler.getImplementedBy? env name).isSome || isExtern env name then
        throwError "execution override in {name}"
  logInfo m!"Tile audit: {declarations} declarations, {theorems} theorems; zero admissions, zero added axioms, only standard axioms, no execution overrides"
