import SClean.BlockData
import SClean.ScalarExecution

/-!
[inferred] Joint symbolic execution proposes a finite value certificate for
whole basic blocks. The semantic lifting of memory/control is separate: a
passing computation here is not an unconditional machine simulation theorem.
-- @ref LLP 0002.003#34-producers — check forwarding against typed instructions, not producer rewrite labels.
-/
namespace SClean.Symbolic
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

structure Pair where
  source : Nat → Term
  target : Nat → Term

abbrev Values := Nat → Term

def update (values : Values) (location : Nat) (value : Term) : Values :=
  fun q => if q = location then value else values q

def initial (live : List Nat) : Pair :=
  ⟨Term.input,fun q => if q ∈ live ∨ q = 33 then .input q else .input (500000+q)⟩

def executeScalar (instruction : Arm64.Instr) (values : Values) : Option Values :=
  match Scalar.compile instruction values with
  | some action => some (fun q => (action.run values q).normalize)
  | none => none

def ordinary (instruction : Arm64.Instr) (values : Values) : Option Values :=
  match instruction with
  | .memory load .x rt 6 (.offset offset) =>
    if rt.toNat = 30 then some values else
      if offset.toNat%8 = 0 ∧ offset.toNat+8 ≤ 25904 ∧ rt.toNat < 31 then
        let slot := 100000+offset.toNat
        some (if load then update values rt.toNat (values slot) else update values slot (values rt.toNat))
      else none
  | _ => executeScalar instruction values

def optional (instruction : Option Arm64.Instr) (values : Values) : Option Values :=
  match instruction with | none => some values | some instruction => ordinary instruction values

def same (left right : Term) : Bool := decide (left = right)

def pairedOrdinary (source : Arm64.Instr) (target : Option Arm64.Instr) (state : Pair) : Option Pair := do
  return ⟨← ordinary source state.source,← optional target state.target⟩

def poolAddress (source target : Term) : Bool :=
  match source,target with
  | .apply (.add .x64 false false) (.input 30000000) index _ _,
      .apply (.add .x64 false false) (.input 40000000) other _ _ => same index other
  | _,_ => false

def branchCheck (index : Nat) (instruction : Arm64.Instr) (target : Option Arm64.Instr) (state : Pair) : Bool :=
  match instruction,target with
  | .compareBranch width nonzero register _,none =>
    match state.source register.toNat with
    | .literal value => decide (((value.setWidth width.bits != 0) == nonzero) = false)
    | _ => false
  | .compareBranch width nonzero register _,some (.branch false _) =>
    match state.source register.toNat with
    | .literal value => decide (((value.setWidth width.bits != 0) == nonzero) = true)
    | _ => false
  | .compareBranch _ _ register _,some _ | .testBranch _ register _ _,some _ =>
    same (state.source register.toNat) (state.target register.toNat)
  | .branchCond ..,some _ => same (state.source 32) (state.target 32)
  | .branch ..,some _ | .branchReg 30 true,some _ => true
  | _,_ => false

def step (index : Nat) (after : List Nat) (instruction : Arm64.Instr)
    (target : Option Arm64.Instr) (state : Pair) : Option Pair :=
  match instruction with
  | .branch .. | .branchCond .. | .compareBranch .. | .testBranch .. | .branchReg .. =>
    if branchCheck index instruction target state then some state else none
  | .adr false rd offset =>
    if (BitVec.ofNat 64 (4*index)+offset).toNat = 4*8985 ∧ rd.toNat < 31 then
      match target with
      | some (.adr false rt off) =>
        if rt = rd ∧ (BitVec.ofNat 64 (4*Position.point index)+off).toNat = 4*6027 then
          some ⟨update state.source rd.toNat (.input 30000000),update state.target rd.toNat (.input 40000000)⟩
        else none
      | _ => none
    else none
  | .memory load size rt rn (.offset offset) =>
    if rn = 6 then pairedOrdinary instruction target state else
      let result := Term.input (10000000+index)
      if rt.toNat < 31 ∧ rn.toNat < 31 ∧ size ≠ .q then
        match target with
        | none => if load then some ⟨update state.source rt.toNat result,state.target⟩ else none
        | some next =>
          if next = instruction then
            let addressEqual := same (state.source rn.toNat) (state.target rn.toNat)
            let pool := load && decide (size = .b) && decide (offset = 0) &&
              poolAddress (state.source rn.toNat) (state.target rn.toNat)
            if load then
              if addressEqual || pool then
                some ⟨update state.source rt.toNat result,update state.target rt.toNat result⟩
              else none
            else if addressEqual && same (state.source rt.toNat) (state.target rt.toNat) then
              let reset (side : Bool) (values : Values) : Values := fun q =>
                if 100000 ≤ q then
                  if q ∈ after then .input (2000000000+1000000*index+q)
                  else .input (if side then 4000000000+1000000*index+q else 6000000000+1000000*index+q)
                else values q
              some ⟨reset false state.source,reset true state.target⟩
            else none
          else none
      else none
  | _ => pairedOrdinary instruction target state

def shape (block : BlockData.Block) : Bool :=
  decide (block.source.size = block.stop-block.start) && decide (block.target.size = block.source.size) &&
    decide (block.afters.size = block.source.size) &&
    block.source.zipIdx.all (fun (instruction,offset) =>
      decide (instruction = Position.source (block.start+offset)) &&
      decide (block.target[offset]?.getD none =
        if Position.kept (block.start+offset) then some (Position.target (Position.point (block.start+offset))) else none))

def execute (block : BlockData.Block) : Option Pair :=
  block.source.zipIdx.foldlM (fun state (instruction,offset) =>
    step (block.start+offset) (block.afters[offset]?.getD []) instruction
      (block.target[offset]?.getD none) state) (initial block.live)

def outputCheck (block : BlockData.Block) (state : Pair) : Bool :=
  block.out.all (fun q => if q = 30 then true else same (state.source q) (state.target q))

def check (block : BlockData.Block) : Bool := shape block &&
  match execute block with | none => false | some state => outputCheck block state

#eval show IO Unit from do
  let mut bad := #[]
  let mut steps := #[]
  for i in [:BlockData.blocks.size] do
    let block := BlockData.blocks[i]!
    if !(shape block) then IO.println s!"block shape failure {i}"
    match execute block with
    | some state =>
      let missing := block.out.filter (fun q => q ≠ 30 && !(same (state.source q) (state.target q)))
      unless missing.isEmpty do
        bad := bad.push i
        if bad.size ≤ 8 then
          IO.println s!"block {i} ctx {block.context} [{block.start},{block.stop}) output {missing}"
          for q in missing.take 3 do IO.println s!"  {q}: {repr (state.source q)} / {repr (state.target q)}"
    | none =>
      bad := bad.push i
      let mut state := initial block.live
      for offset in [:block.source.size] do
        let instruction := block.source[offset]!
        match step (block.start+offset) (block.afters[offset]?.getD []) instruction (block.target[offset]?.getD none) state with
        | some next => state := next
        | none =>
          steps := steps.push (block.start+offset)
          if bad.size ≤ 8 then IO.println s!"block {i} ctx {block.context} failed step {block.start+offset}: {repr instruction} / {repr (block.target[offset]?.getD none)}"
          break
  IO.println s!"Symbolic blocks: {BlockData.blocks.size}; failed {bad.size}; step sites {steps.toList.eraseDups}"
  let data := Json.mkObj [("blocks",toJson BlockData.blocks.size),("failed",toJson bad), ("stepSites",toJson steps)]
  IO.FS.writeFile "raw/clean/symbolic-result.json" data.pretty

end SClean.Symbolic
