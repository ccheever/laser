import SDscan.Split.InlineIdent.Replay.Data

/-! [inferred] Recompute effects, actual edges, and live demands independently.
-- @ref LLP 0002.003#34-producers — context labels and proposed bitsets are checked against frozen instructions.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def keyBits (keys : List Nat) : Nat := keys.foldl (fun bits key => bits ||| 2^key) 0
def homeBits (homes : List Nat) : Nat := keyBits (homes.map (fun offset => 64+replayData.homes.findIdx (· == offset)))
def subsetBits (left right : Nat) : Bool := (left &&& right) == left

def replayEffects (index : Nat) : Option (Nat × Nat) :=
  if index = 1832 then some (keyBits [6,11,10],keyBits [0,1,4,8,11,12,13,17,30,32] ||| homeBits replayData.helperHomes)
  else if index = 3360 then some (keyBits [6,5,7],keyBits [0,1,4,5,8,17,30,32] ||| homeBits replayData.inlineHomes)
  else do
    let (uses,definitions) ← SShape.Split.Values.hardwareEffects (sourceInstruction index)
    let extra := match sourceInstruction index with
      | .memory load .x _ 6 (.offset off) =>
          if replayData.homes.contains off.toNat then
            if load then (homeBits [off.toNat],0) else (0,homeBits [off.toNat])
          else (0,0)
      | _ => (0,0)
    return (keyBits uses ||| extra.1,keyBits definitions ||| extra.2)

def replayNext (context : List Nat) (index : Nat) : List (List Nat × Nat) :=
  let destination := fun off : Addr => (BitVec.ofNat 64 (4*index)+off).toNat/4
  if index = 1832 then [(context,1889)]
  else if index = 3360 then [(context,3446)]
  else match sourceInstruction index with
  | .branch true off => [(context++[index],destination off)]
  | .branch false off => [(context,destination off)]
  | .branchCond _ off | .compareBranch _ _ _ off | .testBranch _ _ _ off =>
      [(context,index+1),(context,destination off)]
  | .branchReg .. => match context.reverse with
      | [] => []
      | call::_ => [(context.dropLast,call+1)]
  | _ => [(context,index+1)]

def replayExit : Nat := keyBits ([0,1,2,6,18] ++ (List.range 12).map (19+·))

def replayJoinCheck (row : ReplayRow) : Bool :=
  if row.index = 1832 then row.next.all fun next =>
    subsetBits ((replayRow next).live &&& homeBits replayData.helperHomes) 0 &&
    subsetBits ((replayRow next).live &&& keyBits [0,1,4,8,12,13,17,30,32]) 0
  else if row.index = 3360 then row.next.all fun next =>
    subsetBits ((replayRow next).live &&& homeBits replayData.inlineHomes) 0 &&
    subsetBits ((replayRow next).live &&& keyBits [0,1,4,8,17,30,32]) 0
  else true

def replayCheck (number : Nat) : Bool :=
  let row := replayRow number
  decide (row.index < 4359 ∧ row.live < 2^(64+replayData.homes.length)) &&
  decide (replayEffects row.index = some (row.uses,row.definitions)) &&
  decide (row.next.map (fun next => ((replayRow next).context,(replayRow next).index)) = replayNext row.context row.index) &&
  row.next.all (fun next => decide (next < 4669) && subsetBits (replayRow next).live (row.live ||| row.definitions)) &&
  subsetBits row.uses row.live &&
  (if row.next.isEmpty then subsetBits replayExit (row.live ||| row.definitions) else true) &&
  replayJoinCheck row

def replayCheckChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4669-64*chunk))).all fun offset => replayCheck (64*chunk+offset)

#eval do
  IO.println s!"Replay check failures: {((List.range 4669).filter (fun number => !replayCheck number))}"

end SDscan.Split.InlineIdent
