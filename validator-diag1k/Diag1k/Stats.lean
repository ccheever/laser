import Diag1k.Probes
open Validator Arm64 Layout Layout.Dscan.SliceG
open SDscan.Split

-- [observed] Compiled counts describe algorithmic demands, not kernel unfolds.
def statsMain : IO Unit := do
  IO.println s!"partition blocks={blocks.size} order={order.size} positions={positions.size}"
  IO.println s!"partition index-value sums: order={order.toList.foldl (·+·) 0}, positions={positions.toList.foldl (·+·) 0}"
  IO.println s!"word arrays: old=6105 new={words.size} oldChunks={pinnedOldChunks.size} newChunks={wordChunks.size}"
  let oldWordValues := (List.range 4423).map fun i => ((pinnedRead i).getD 0).toNat
  let newWordValues := (List.range 4266).map fun i => ((newRead i).getD 0).toNat
  IO.println s!"decode distinct words: old={oldWordValues.eraseDups.length}, new={newWordValues.eraseDups.length}, union={(oldWordValues++newWordValues).eraseDups.length}"
  IO.println s!"decoder forms={forms.length}"
  for b in [blocks[43]!, blocks[906]!] do
    let o := b.oldStart+b.words-1
    let n := b.newStart+b.words-1
    let hint := blockHint (4*(o+1))
    for index in [b.oldStart,o] do
      let word := (pinnedRead index).getD 0
      let found := (forms.zipIdx.find? fun (f,_) => word &&& f.mask == f.bits)
      IO.println s!"decode-word index={index} raw={word.toNat} form={(found.map fun (f,i) => (f.name,i))} instruction={repr (decode word)}"
    IO.println s!"block {repr b}: body={b.words-1}, tail={o}/{n}, fallthrough-hint={hint}, read-only-word-equal={(List.range b.words).all fun k => pinnedRead (b.oldStart+k) == newRead (b.newStart+k)}"
  IO.println s!"dead code chunks={Quote.Dead.model.code.size} live chunks={Quote.Dead.model.live.size} calls={Quote.Dead.model.calls.length}"
  for (label,start,count) in [("dead-last",2240,2119),("source7",3584,512),("source60",3840,64)] do
    let indices := (List.range count).map (start+·)
    IO.println s!"{label}: words={count}, flat-list get cons demand={indices.foldl (fun a i => a+i+1) 0}, CFG edges={indices.foldl (fun a i => a+(Quote.Dead.next i).length) 0}"
  for (label,start) in [("root47",3008),("demand52",3328)] do
    let indices := (List.range 64).map (start+·)
    let edges := indices.foldl (fun a i => a+((Line.codeAt i).map (Line.successors Line.demandData.calls i) |>.getD []).length) 0
    let demandLengths := indices.map (fun i => (Line.live i).length)
    IO.println s!"{label}: words=64 CFG-edges={edges} root-slot-conditions={33*edges} live-list-sum={demandLengths.foldl (·+·) 0} live-list-max={demandLengths.foldl max 0}"
  IO.println s!"rootData chunks={Line.rootData.rows.size}, rootRow size={(Line.rootRow 3008).size}, demand rows={Line.demandData.rows.size}, code chunks={Line.demandData.code.size}, calls={Line.demandData.calls.length}"
  IO.println s!"image stage4 words={(SDscan.imageAt 4).words.length}, codePrefix={SDscan.codePrefix 4}, pools={(SDscan.imageAt 4).poolOffsets.length}, bytes={(Showcase.FragmentV1.lexerS3.constants).foldl (fun a p => a+p.bytes.length) 0}"

#eval statsMain

-- [observed] Counts comparisons in the specified List.contains algorithms.
def memTests (key : Nat) : List Nat → Nat
  | [] => 0
  | a::as => if a == key then 1 else 1+memTests key as

def membershipStats : IO Unit := do
  let mut usesTests := 0
  let mut defTests := 0
  let mut liveTests := 0
  let mut liveSearches := 0
  for k in List.range 64 do
    let i := 3328+k
    if let some instruction := Line.codeAt i then
      let (uses,defs) := Line.effects instruction
      let row := Line.live i
      for key in uses do usesTests := usesTests+memTests key row
      for next in Line.successors Line.demandData.calls i instruction do
        for key in Line.live next do
          defTests := defTests+memTests key defs
          if !defs.contains key then
            liveTests := liveTests+memTests key row
            liveSearches := liveSearches+1
  IO.println s!"demand52 membership Nat comparisons: uses={usesTests}, definitions={defTests}, outgoing={liveTests}, outgoing searches={liveSearches}"
  let pairs := (SDscan.imageAt 4).poolOffsets.zip Showcase.FragmentV1.lexerS3.constants
  let mut imageSteps := 0
  let mut constantSteps := 0
  for (pool,data) in pairs do
    for j in List.range data.bytes.length do
      imageSteps := imageSteps+(pool.offset+j)/4+1
      constantSteps := constantSteps+j+1
  IO.println s!"static pool bytes: original image List.get cons visits={imageSteps}, source-byte List.get cons visits={constantSteps}"

#eval membershipStats

#eval IO.println s!"opaque-only blocks={(blocks.toList.filter fun b => !blockVia (quickMap map blockHint) pinnedView map b).length}"
#eval IO.println s!"opaque-only block indices={(List.range blocks.size).filter fun i => !blockVia (quickMap map blockHint) pinnedView map blocks[i]!}"
