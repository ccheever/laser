import CheckCost.Mirror.Control

-- @ref LLP 0010.002#3-stages — one theorem replaces every certificate function snapshot.
namespace CheckCost.Mirror
open Validator Validator.Showcase.FragmentV1 Validator.Lower.FragmentV1
open ConcreteCertificate (state item node call)
set_option maxRecDepth 10000
set_option maxHeartbeats 400000

theorem ingress_eq (ctx : Lower.FragmentV1Alloc.Context) :
    Related (Certificate.ingress (context ctx)) (Lower.FragmentV1Alloc.ingress ctx) := by
  unfold Certificate.ingress Lower.FragmentV1Alloc.ingress
  mirror_finish

theorem lowerFunction_eq (p : Program) (a : AllocationCandidate) (fn : Function) :
    Related (Certificate.lowerFunction p a fn) (Lower.FragmentV1Alloc.lowerFunction p a fn) := by
  unfold Certificate.lowerFunction Lower.FragmentV1Alloc.lowerFunction
  repeat' first
    | mirror_using ingress_eq
    | mirror_using statement_eq
    | mirror_using addNode_eq
    | mirror_step

theorem lowerFunctionState_eq (p : Program) (a : AllocationCandidate) (fn : Function) (fresh : Nat) :
    Certificate.lowerFunctionState p a fn fresh =
      (Lower.FragmentV1Alloc.lowerFunctionState p a fn fresh).map state := by
  have h := lowerFunction_eq p a fn ({fresh} : Lower.FragmentV1Alloc.BuildState)
  unfold Certificate.lowerFunctionState Lower.FragmentV1Alloc.lowerFunctionState
  change (do let (_, s) ← Certificate.lowerFunction p a fn (state {fresh}); pure s) = _
  rw [h]
  cases hr : Lower.FragmentV1Alloc.lowerFunction p a fn {fresh} <;>
    simp only [hr, StateT.run, bind, Except.bind, pure, Except.pure, Except.map]

#print axioms ingress_eq
#print axioms lowerFunction_eq
#print axioms lowerFunctionState_eq
end CheckCost.Mirror
