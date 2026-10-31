import SDscan.Split.Quote.SavedChecks

/-! [inferred] Backward demand for initialization of the quote LR home.
Calls retain the continuation's demand in LR provenance; returns discharge
that demand from the actual saved pointer rather than every CFG successor.
-- @ref LLP 0002.003#34-producers — propose a finite, call-aware initialization certificate.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
local instance : Inhabited Instr := ⟨.branch false 0⟩

syntax (name := quoteReadyModel) "quote_ready_model%" : term
open Meta Elab Term in
@[term_elab quoteReadyModel] unsafe def elabQuoteReadyModel : TermElab := fun _ _ => do
  let code := (Array.range 4359).map Dead.code
  let next := (Array.range 4359).map Dead.next
  let mut ready := Array.replicate 4359 false
  for iteration in [:10000] do
    let mut changed := false
    for offset in [:4359] do
      let i := 4358-offset
      let out := match code[i]! with
        | .branchReg .. => false
        | .branch true _ => ready[i+1]?.getD false || (next[i]!).any (fun j => ready[j]?.getD false)
        | _ => (next[i]!).any (fun j => ready[j]?.getD false)
      let value := i != 3200 && (i == 3669 || out)
      if ready[i]! != value then
        ready := ready.set! i value
        changed := true
    if !changed then
      logInfo m!"Quote LR initialization demand: {iteration+1} iterations, entry={ready[0]!}"
      return toExpr ((Array.range 69).map fun j => ready.extract (64*j) (64*(j+1)))
  throwError "quote LR demand did not converge"

def readyModel : Array (Array Bool) := quote_ready_model%
def readyAt (i : Nat) : Bool := (readyModel[i/64]?.getD #[])[i%64]?.getD false

def readyPointCheck (i : Nat) : Bool :=
  (if i == 3669 then readyAt i else true) &&
    (match Dead.code i with
      | .branchReg .. => true
      | .branch true _ => (!readyAt (i+1) || readyAt i) &&
          (Dead.next i).all (fun j => !readyAt j || readyAt i || i == 3200)
      | _ => (Dead.next i).all (fun j => !readyAt j || readyAt i || i == 3200))

def readyChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4359-64*chunk))).all fun k => readyPointCheck (64*chunk+k)

end SDscan.Split.Quote
