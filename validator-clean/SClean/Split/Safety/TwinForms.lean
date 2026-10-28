import SClean.Split.Safety.SourceForm

/-!
[inferred] Identical promoted executions differ only in LR and the short
canonical-pool address sequence. Check the scalar read sets around that
sequence before using ordinary input congruence.
-- @ref LLP 0002.003#34-producers — validate source relocation forms against the pinned instructions.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def poolTemporary (index : Nat) : Bool := decide (4995 ≤ index ∧ index ≤ 5000)

def twinLive (index : Nat) : List Nat :=
  (List.range 31).filter (fun register => decide (register ≠ 30) &&
    (decide (register ≠ 1) || !poolTemporary index) &&
    decide (register ≠ 0 ∨ index ≠ 4996)) ++ [32]

def twinSuccessors (index : Nat) (instruction : Arm64.Instr) : List Nat :=
  let destination := fun offset : Addr => (BitVec.ofNat 64 (4*index)+offset).toNat/4
  match instruction with
  | .branch _ offset => [destination offset]
  | .branchCond _ offset | .compareBranch _ _ _ offset | .testBranch _ _ _ offset => [index+1,destination offset]
  | .branchReg .. => []
  | _ => [index+1]

def twinCarry (index : Nat) : Bool :=
  match SPromote.Static.effects (Position.source index) with
  | none => false
  | some effects => (twinSuccessors index (Position.source index)).all fun next =>
    (twinLive next).all (fun register => effects.definitions.contains register || (twinLive index).contains register)

def twinForm (index : Nat) : Bool :=
  if index = 4994 ∨ index = 4995 ∨ index = 4996 then true else
  match Position.source index with
  | .memory _ _ _ _ (.offset _) => !poolTemporary index
  | .branch _ _ | .branchCond _ _ => true
  | .compareBranch _ _ register _ | .testBranch _ register _ _ =>
    decide (register.toNat ≠ 30) && (!poolTemporary index || decide (register.toNat ≠ 1))
  | .branchReg register returned => decide (register = 30 ∧ returned = true)
  | instruction =>
    SPromote.PureSound.supported instruction &&
      match SPromote.Static.effects instruction with
      | none => false
      | some effects => !effects.uses.contains 30 &&
        (!poolTemporary index || !effects.uses.contains 1)

def twinFormChunk (chunk : Nat) : Bool :=
  (Array.range (min 64 (8985-64*chunk))).all (fun offset =>
    twinForm (64*chunk+offset) && twinCarry (64*chunk+offset))

#eval (Array.range 141).filter (fun chunk => !twinFormChunk chunk)

end SClean.Split.Safety
