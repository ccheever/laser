/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedImplicitReturn.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedFrameContracts
import S4Homes.Recipe.QRet.ImplicitReturn

/-!
[inferred] Strengthen nested return preparation with scoped expression and
private result-store paths while retaining the existing ReturnReady relation.
-- @ref LLP 0002.003#118-s4-the-route — preserve public scope through explicit and implicit return preparation.
-/
namespace SClean.Split.Values.Source.ScopedReturn
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open S4Homes S4Homes.Recipe S4Homes.Recipe.QRet
open Validator.Lower.FragmentV1.Recipe
open Simulation.Frames
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem implicit_return (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : S4Homes.Recipe.QRet.Static p candidate image) (_homes : HomeLaws) :
    ScopedFrames.ImplicitReturnCorrect scopeFrame codeBase p image := by
  intro a ir next s related todo void returned _safe
  obtain ⟨caller, rest, callers, _⟩ := Simulation.Frames.returnValues_void ir next returned
  have nonentry := nested_not_entry p image a ir s related caller rest callers
  obtain ⟨node, nodeMember, nodeFunction, _nodePath, nodeSource, nodePC⟩ :=
    empty_current_end p image a ir s related todo
  obtain ⟨fn, lookup, _⟩ := related.frameShape.1
  have name := (Simulation.Frames.lookup_function lookup).2
  obtain ⟨layout, member, function, before, after, instructions, offset⟩ :=
    static_end_egress p candidate image h fn
      (by simpa only [name] using lookup) (by simpa only [name] using nonentry)
      node nodeMember (nodeFunction.trans name.symm) nodeSource
  have pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 (4 * before.length) := by
    rw [nodePC, offset]
  exact ⟨s, PublicSegments.refl image scopeFrame codeBase s, [], layout, before, after,
    dataRel_of_stateRel related, returned, member, function.trans name,
    void_result_slots p candidate image h a ir s related void layout member (function.trans name),
    instructions, pc⟩

#print axioms implicit_return
end SClean.Split.Values.Source.ScopedReturn
