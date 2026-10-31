import SDscan.Split.Quote.Code

/-! [inferred] Backward liveness for the only extra clobbers on a hit: x8 and
v0–v5. Calls enter their real callee; returns conservatively cover every call
continuation. The evaluated proposal is checked in the kernel.
-- @ref LLP 0002.003#34-producers — check deadness rather than assuming scratch values irrelevant.
-/
namespace SDscan.Split.Quote.Dead
open Validator Arm64 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

local instance : Inhabited Instr := ⟨.branch false 0⟩

-- Bits 0–6 stand for x8 and v0–v5 respectively.
def gp (r : Reg) : Nat := if r == 8 then 1 else 0
def vec (r : Reg) : Nat := if r.toNat < 6 then 2^(r.toNat+1) else 0
def operand : Operand → Nat
  | .imm _ => 0
  | .shifted r .. | .extended r .. => gp r

def address : Address → Nat
  | .reg r .. => gp r
  | _ => 0

def writeback (base : Reg) : Address → Nat
  | .pre _ | .post _ => gp base
  | _ => 0

def effects : Instr → Nat × Nat
  | .addSub _ _ _ d n rhs | .logical _ _ _ d n rhs => (gp n ||| operand rhs,gp d)
  | .moveWide _ op d .. => (if op == .movk then gp d else 0,gp d)
  | .bitfield _ _ d n .. | .bit _ _ d n => (gp n,gp d)
  | .shiftVar _ _ d n m => (gp n ||| gp m,gp d)
  | .multiply _ _ d n m a => (gp n ||| gp m ||| gp a,gp d)
  | .adr _ d _ => (0,gp d)
  | .branch .. => (0,0)
  | .branchCond .. => (0,0)
  | .compareBranch _ _ r _ | .testBranch _ r .. | .branchReg r _ => (gp r,0)
  | .condCompare _ _ n rhs .. => (gp n ||| operand rhs,0)
  | .select _ _ d n m _ => (gp n ||| gp m,gp d)
  | .memory load size t n mode =>
    (gp n ||| address mode ||| (if load then 0 else if size == .q then vec t else gp t),
      writeback n mode ||| if load then (if size == .q then vec t else gp t) else 0)
  | .pair load _ t u n mode =>
    (gp n ||| address mode ||| if load then 0 else gp t ||| gp u,
      writeback n mode ||| if load then gp t ||| gp u else 0)
  | .literal vector t _ => (0,if vector then vec t else gp t)
  | .vecMovi d .. => (0,vec d)
  | .vecDup d n index => (if index.isSome then vec n else gp n,vec d)
  | .vecTbl d n m | .vecLogical _ d n m | .vecExt d n m _ => (vec n ||| vec m,vec d)
  | .vecCompare _ d n m => (vec n ||| (m.map vec).getD 0,vec d)
  | .vecShift _ _ d n _ | .vecShrn d n _ | .vecReduce _ d n => (vec n,vec d)
  | .vecToGP _ _ d n _ => (vec n,gp d)
  | .vecIns _ d n _ => (vec d ||| gp n,vec d)

structure Model where
  code : Array (Array Instr)
  calls : List Nat
  live : Array (Array Nat)

deriving instance ToExpr for Model

syntax (name := quoteDeadModel) "quote_dead_model%" : term
open Meta Elab Term in
@[term_elab quoteDeadModel] unsafe def elabQuoteDeadModel : TermElab := fun _ _ => do
  let code := (Array.range 4359).map fun i =>
    (Arm64.decode (WordTransport.wordAt 2 i)).getD (.branch false 0)
  let calls := (List.range 4359).filterMap fun i => match code[i]! with
    | .branch true _ => some (i+1)
    | _ => none
  let next (i : Nat) : List Nat :=
    let dest (off : Addr) := (BitVec.ofNat 64 (4*i)+off).toNat/4
    match code[i]! with
    | .branch _ off => [dest off]
    | .branchCond _ off | .compareBranch _ _ _ off | .testBranch _ _ _ off => [i+1,dest off]
    | .branchReg .. => calls
    | _ => [i+1]
  let mut live := Array.replicate 4359 (0 : Nat)
  for iteration in [:10000] do
    let mut changed := false
    for offset in [:4359] do
      let i := 4358-offset
      let e := effects code[i]!
      let out := (next i).foldl (fun mask j => mask ||| live[j]?.getD 0) 0
      let wanted := e.1 ||| (out &&& (127-e.2))
      if wanted != live[i]! then
        live := live.set! i wanted
        changed := true
    if !changed then
      logInfo m!"Quote scratch liveness: {iteration+1} iterations"
      let chunk {α : Type} (a : Array α) := (Array.range 69).map fun j => a.extract (64*j) (64*(j+1))
      return toExpr (Model.mk (chunk code) calls (chunk live))
  throwError "scratch liveness did not converge"

def model : Model := quote_dead_model%
def code (i : Nat) : Instr := (model.code[i/64]?.getD #[])[i%64]?.getD (.branch false 0)
def live (i : Nat) : Nat := (model.live[i/64]?.getD #[])[i%64]?.getD 0

def next (i : Nat) : List Nat :=
  let dest (off : Addr) := (BitVec.ofNat 64 (4*i)+off).toNat/4
  match code i with
  | .branch _ off => [dest off]
  | .branchCond _ off | .compareBranch _ _ _ off | .testBranch _ _ _ off => [i+1,dest off]
  | .branchReg .. => model.calls
  | _ => [i+1]

def check (i : Nat) : Bool :=
  let e := effects (code i)
  decide (Arm64.decode (WordTransport.wordAt 2 i) = some (code i)) &&
  decide (e.1 &&& (127-live i) = 0) &&
  (next i).all (fun j => decide (j < 4359 ∧ live j &&& (127-e.2) &&& (127-live i) = 0))

def chunk (j : Nat) : Bool := (List.range (min 64 (4359-64*j))).all (fun k => check (64*j+k))

#eval show IO Unit from do
  IO.println s!"Scratch live at 3669 / 3677 / 3719 / 761: {live 3669}, {live 3677}, {live 3719}, {live 761}"
  IO.println s!"Scratch check failures: {(List.range 4359).filter (fun i => !check i)}"

end SDscan.Split.Quote.Dead
