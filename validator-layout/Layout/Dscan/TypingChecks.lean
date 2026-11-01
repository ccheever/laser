import Layout.Dscan.Relation

/-! [observed] Finite word evidence for the proposed T route. These checks
cover instruction forms and syntactic predecessors, not a universal Typing.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — inspect the exact image rather than infer pointer producers from a trace.
-/
namespace Layout.Dscan.TypingChecks
open Validator Arm64 Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def staticEnv (word : Nat) : AddressUse.Env := fun r =>
  if r.val = 30 then .link
  else if r.val = 1 && (word = 2338 || word = 2339) then .pool
  else if r.val = 1 && word = 2340 then .dead
  else .data

def decodedWords : List (BitVec 32 × Nat) := (oldImage.words.take 4423).zipIdx

def localCheck (pair : BitVec 32 × Nat) : Bool :=
  let word := pair.2
  match decode pair.1 with
  | none => true
  | some i => siteCheck (staticEnv word) i

def local_forms : Bool := decodedWords.all localCheck
#eval ("local instruction forms", local_forms)

def only_adr : Bool := decodedWords.all (fun (raw,word) =>
    match decode raw with
    | some (.adr page rd off) => decide (word = 2337 ∧ page = false ∧ rd = 1 ∧ off = 14760)
    | _ => true)

theorem threshold_words :
    oldWords[2335]?.bind decode = some (.addSub .x64 true true 31 9 (.imm 309)) ∧
    oldWords[2336]?.bind decode = some (.branchCond 2 16) ∧
    oldWords[2337]?.bind decode = some (.adr false 1 14760) ∧
    oldWords[2338]?.bind decode = some (.memory true .b 10 1 (.reg 9 .uxtx 0)) ∧
    oldWords[2339]?.bind decode = some (.branch false 4) ∧
    oldWords[2340]?.bind decode = some (.moveWide .x64 .movz 1 48 0) := by decide +kernel

/-- [observed] The separate continuation check excludes every BL return address
from the three critical PCs; RET edges therefore add no predecessor here. -/
def predecessorCheck (pair : BitVec 32 × Nat) : Bool :=
  let word := pair.2
  match decode pair.1 with
  | none => true
  | some i => (successors [] (4*word) i).all fun dst =>
    if dst = 4*2338 then decide (word = 2337)
    else if dst = 4*2339 then decide (word = 2338)
    else if dst = 4*2340 then decide (word = 2336 ∨ word = 2339)
    else true

def critical_predecessors : Bool := decodedWords.all predecessorCheck &&
    decodedWords.all (fun (raw,word) => match decode raw with
      | some (.branch true _) => decide (word+1 ≠ 2338 ∧ word+1 ≠ 2339 ∧ word+1 ≠ 2340)
      | _ => true)
#eval ("critical predecessors including BL continuations", critical_predecessors)

/-- [observed] The finite check includes scalar destinations, GP loads,
literal loads and memory writeback as possible writes to x30. -/
def linkWriteCheck (i : Instr) : Bool :=
  match pureEffect i with
  | some effect => decide (effect.output ≠ some 30)
  | none => match i with
    | .memory load size rt rn mode =>
      (match mode with | .pre _ | .post _ => rn != 30 | _ => true) &&
      if load && rt = 30 && size != .q then
        match size,rn,mode with | .x,6,.offset _ => true | _,_,_ => false
      else true
    | .adr _ rd _ => rd != 30
    | .literal vector rt _ => vector || rt != 30
    | .pair load _ rt rt' rn mode =>
      (match mode with | .pre _ | .post _ => rn != 30 | _ => true) &&
      (!load || (rt != 30 && rt' != 30))
    | _ => true

def link_writers : Bool := decodedWords.all (fun (raw,_) =>
    match decode raw with | some i => linkWriteCheck i | none => true)
#eval ("only one ADR at word 2337", only_adr)
#eval ("all non-BL x30 writes are direct frame reloads", link_writers)

#print axioms threshold_words
end Layout.Dscan.TypingChecks
