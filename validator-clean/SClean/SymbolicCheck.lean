import SClean.Tables

-- @ref LLP 0002.003#34-producers — diagnostic computation is separate from kernel certificates.
namespace SClean.Symbolic
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

#eval show IO Unit from do
  let mut bad := #[]
  let mut steps := #[]
  for i in [:BlockData.blocks.size] do
    IO.FS.writeFile "raw/clean/symbolic-progress.txt" s!"block {i}/{BlockData.blocks.size}: shape"
    if i%100 == 0 then IO.eprintln s!"symbolic checking block {i}/{BlockData.blocks.size}"
    let block := BlockData.blocks[i]!
    if !(shape block) then IO.println s!"block shape failure {i}"
    IO.FS.writeFile "raw/clean/symbolic-progress.txt" s!"block {i}/{BlockData.blocks.size}: execute"
    match Tables.execute block with
    | some table =>
      let state := Tables.interpret table
      let missing := block.out.filter (fun q => q ≠ 30 && !(same (state.source q) (state.target q)))
      unless missing.isEmpty do
        bad := bad.push i
        if bad.size ≤ 8 then
          IO.println s!"block {i} ctx {block.context} [{block.start},{block.stop}) output {missing}"
          for q in missing.take 3 do
            let describe := fun term : Term => match term with
              | .input q => s!"input {repr q}"
              | .literal value => s!"constant {value.toNat}"
              | .apply op _ _ _ _ => s!"operation {repr op}"
            IO.println s!"  {q}: {describe (state.source q)} / {describe (state.target q)}"
    | none =>
      bad := bad.push i
      let selected := Tables.keys block
      let mut table := Tables.reify selected (initial block.live)
      for offset in [:block.source.size] do
        let instruction := (block.source[offset]?.getD (.branch false 0))
        match step (block.start+offset) (block.afters[offset]?.getD []) instruction (block.target[offset]?.getD none) (Tables.interpret table) with
        | some next => table := Tables.reify selected next
        | none =>
          steps := steps.push (block.start+offset)
          if bad.size ≤ 8 then IO.println s!"block {i} ctx {block.context} failed step {block.start+offset}: {repr instruction} / {repr (block.target[offset]?.getD none)}"
          if block.start+offset == 5353 then
            let state := Tables.interpret table
            IO.println s!"pool shape {poolAddress (state.source 0) (state.target 0)}"
            IO.println s!"pool source: {repr (state.source 0)}"
            IO.println s!"pool target: {repr (state.target 0)}"
          break
  IO.println s!"Symbolic blocks: {BlockData.blocks.size}; failed {bad.size}; step sites {steps.toList.eraseDups}"
  let data := Lean.Json.mkObj [("blocks",Lean.toJson BlockData.blocks.size),("failed",Lean.toJson bad), ("stepSites",Lean.toJson steps)]
  IO.FS.writeFile "raw/clean/symbolic-result.json" data.pretty

end SClean.Symbolic
