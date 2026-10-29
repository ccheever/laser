import SShape.Split.Safety.Monitor
import SPromote.ScalarFrame

/-!
[inferred] A separate liveness proposal follows real call edges and admits
every call continuation at a return. Unlike a clobber summary, it supports
instruction-by-instruction data equality through the callee itself.
-- @ref LLP 0002.003#34-producers — check every proposed use and carry edge against the frozen typed source.
-/
namespace SShape.Split.Safety.Local
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

structure Data where
  calls : List Nat
  live : Array (Array (List Nat))
  deriving Repr
deriving instance ToExpr for Data

def defs (instruction : Instr) : List Nat := match instruction with
  | .branch true _ => [30]
  | .memory load _ rt _ _ => if load then SPromote.Static.register rt else []
  | _ => ((STune.Checker.effects instruction).getD ([],[])).2

def uses (instruction : Instr) : List Nat := match instruction with
  | .branch true _ => []
  | .memory load _ rt rn mode =>
      (SPromote.Static.register rn ++ SPromote.Static.addressInputs mode ++
        (if load then [] else SPromote.Static.register rt)).filter (· != 30)
  | _ => ((STune.Checker.effects instruction).getD ([],[])).1.filter (· != 30)

syntax (name := safetyData) "shape_safety_data%" : term
open Meta Elab Term in
@[term_elab safetyData] unsafe def elabSafetyData : TermElab := fun _ _ => do
  let code ← evalExpr (Nat → Instr) (← mkArrow (mkConst ``Nat) (mkConst ``Instr)) (mkConst ``Certificate.source)
  let reads ← evalExpr (Instr → List Nat) (← mkArrow (mkConst ``Instr) (mkApp (mkConst ``List [Level.zero]) (mkConst ``Nat))) (mkConst ``uses)
  let writes ← evalExpr (Instr → List Nat) (← mkArrow (mkConst ``Instr) (mkApp (mkConst ``List [Level.zero]) (mkConst ``Nat))) (mkConst ``defs)
  let calls := (List.range 4419).filter (fun i => match code i with | .branch true _ => true | _ => false)
  let graph := (Array.range 4419).map fun i =>
    let dest := fun off : Addr => (BitVec.ofNat 64 (4*i)+off).toNat/4
    match code i with
    | .branch _ off => [dest off]
    | .branchCond _ off | .compareBranch _ _ _ off | .testBranch _ _ _ off => [i+1,dest off]
    | .branchReg .. => calls.map (·+1)
    | _ => if i+1 < 4419 then [i+1] else []
  let mut live : Array (List Nat) := Array.replicate 4419 []
  let mut converged := false
  for _ in [:1000] do
    let mut changed := false
    for reverse in [:4419] do
      let i := 4418-reverse
      let defined := writes (code i)
      let carried := (graph[i]!).flatMap (fun j => live[j]?.getD [])
      let value := ((reads (code i) ++ carried.filter (fun q => !defined.contains q)).filter (· != 30)).mergeSort (· ≤ ·) |>.eraseDups
      if live[i]! != value then
        live := live.set! i value
        changed := true
    if !changed then
      converged := true
      break
  unless converged do throwError "safety liveness producer failed to converge"
  let chunks := (Array.range ((live.size+63)/64)).map (fun b => live.extract (64*b) (64*(b+1)))
  return toExpr (Data.mk calls chunks)

def data : Data := shape_safety_data%
def live (i : Nat) : List Nat := (data.live[i/64]?.getD #[])[i%64]?.getD []

def next (i : Nat) : List Nat :=
  let dest := fun off : Addr => (BitVec.ofNat 64 (4*i)+off).toNat/4
  match Certificate.source i with
  | .branch _ off => [dest off]
  | .branchCond _ off | .compareBranch _ _ _ off | .testBranch _ _ _ off => [i+1,dest off]
  | .branchReg .. => data.calls.map (·+1)
  | _ => if i+1 < 4419 then [i+1] else []

def plain : Address → Bool
  | .offset _ | .reg .. => true
  | _ => false

def addressData (rn : Reg) (mode : Address) : Bool :=
  decide (rn.toNat < 30) && plain mode &&
    (SPromote.Static.addressInputs mode).all (fun q => decide (q < 30))

def form (instruction : Instr) : Bool := match instruction with
  | .memory load size rt rn mode =>
    decide (size ≠ .q ∧ rt.toNat < 31) && addressData rn mode &&
      (if rt = 30 then match mode with
       | .offset off => decide (size = .x ∧ rn = 6 ∧ off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 ∧ off.toNat ∈ SPromote.Context.links)
       | _ => false
       else true)
  | .branchReg rn returned => decide (rn = 30 ∧ returned = true)
  | .adr page rd off => decide (page = false ∧ rd.toNat < 30)
  | .branch .. | .branchCond .. => true
  | .compareBranch _ _ rt _ | .testBranch _ rt .. => decide (rt.toNat < 30)
  | _ => SPromote.PureSound.supported instruction &&
      match SPromote.Static.effects instruction with
      | some effects => (effects.uses++effects.definitions).all (fun q => decide (q < 34 ∧ q ≠ 30))
      | none => false

def boundary (i : Nat) : Bool :=
  !decide (76 < i ∧ i < 91) && !decide (3362 < i ∧ i < 3376) &&
    !decide (3390 < i ∧ i < 3413) && !decide (1844 < i ∧ i < 1867) &&
    !decide (3934 < i ∧ i < 3967)

def entry (i : Nat) : Bool := decide (i ∈ [76,3362,3390,1844,3934])

def check (i : Nat) : Bool :=
  form (Certificate.source i) &&
  (live i).all (fun q => decide (q < 34 ∧ q ≠ 30)) &&
  (uses (Certificate.source i)).all (fun q => decide (q ∈ live i)) &&
  (next i).all (fun j => decide (j < 4419) &&
    (live j).all (fun q => decide (q ∈ defs (Certificate.source i) ∨ q ∈ live i)) &&
    (if boundary i && !entry i then boundary j else true)) &&
  (match Certificate.source i with
   | .branch true _ => decide (i ∈ data.calls)
   | .adr _ _ off => decide (17676 ≤ (BitVec.ofNat 64 (4*i)+off).toNat)
   | _ => true)

def chunk (b : Nat) : Bool :=
  (List.range (min 64 (4419-64*b))).all (fun j => check (64*b+j))

end SShape.Split.Safety.Local
