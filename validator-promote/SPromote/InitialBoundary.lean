import SPromote.Boundary
import SPromote.ContextLookup
import SPromote.LinkFacts
import SPromote.AbstractFacts

/-!
[inferred] The raw-entry relation requires equality only on initially live
locations. The checked entry has no live promoted home; one retained borrowed
word remains byte-equal because both images are disjoint from the private arena.
-- @ref LLP 0002.003#118-s4-the-route — start promotion from arbitrary caller frame bytes.
-/
namespace SPromote.InitialBoundary
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem live_identity : (Context.rowAt 0 0).live.all (fun q => decide (Context.plan 0 q = q)) = true := by decide +kernel

theorem initial_facts : (Abstract.atIndex 0).reachable = true ∧ (Abstract.atIndex 0).constants = [] ∧
    (Links.atRow 0 0).reachable = true ∧ (Links.atRow 0 0).known = [(30,0)] ∧ Target.point 0 = 0 := by decide +kernel

theorem views (frame : Addr) (source target : Arm64.State)
    (registers : source.x = target.x) (flags : source.flags = target.flags)
    (frameBytes : ∀ offset, offset < 25904 → source.mem (frame+BitVec.ofNat 64 offset) = target.mem (frame+BitVec.ofNat 64 offset)) :
    WordView.view 3238 frame source = WordView.view 3238 frame target := by
  funext location
  unfold WordView.view
  split
  · rw [registers]
  · split
    · rw [flags]
    · split
      · rename_i privateWord
        apply Lower.readLE_congr
        intro byte bound
        simpa only [BitVec.ofNat_add,BitVec.add_assoc] using frameBytes (location-100000+byte) (by omega)
      · rfl

theorem related (frame code host : Addr) (source target : FragmentV1Machine.State)
    (sourcePC : source.machine.pc = code+72) (targetPC : target.machine.pc = code)
    (registers : source.machine.x = target.machine.x) (flags : source.machine.flags = target.machine.flags)
    (sourceBase : source.machine.x 6 = frame) (sourceLink : source.machine.x 30 = host)
    (stack : source.machine.sp = target.machine.sp) (vectors : source.machine.v = target.machine.v)
    (memory : ∀ address, Boundary.DataByte frame code address → source.machine.mem address = target.machine.mem address)
    (initialized : ∀ address, Boundary.DataByte frame code address → source.initialized address = target.initialized address)
    (frameBytes : ∀ offset, offset < 25904 → source.machine.mem (frame+BitVec.ofNat 64 offset) = target.machine.mem (frame+BitVec.ofNat 64 offset))
    (frameInit : ∀ offset, offset < 25904 → source.initialized (frame+BitVec.ofNat 64 offset) = true →
      target.initialized (frame+BitVec.ofNat 64 offset) = true) :
    Boundary.Related frame code host 0 0 source target := by
  have sameView := views frame source.machine target.machine registers flags frameBytes
  have origins (values : Nat → Addr) (state : Arm64.State) (link : state.x 30 = values 0) :
      Links.Holds values frame (Links.atRow 0 0) state := by
    intro location tag known
    rw [initial_facts.2.2.2.1] at known
    simp only [Abstract.lookup] at known
    split at known
    · rename_i same
      subst location
      have zero : tag = 0 := (Option.some.inj known).symm
      subst tag
      exact (WordView.register 3238 frame state (30 : Fin 31)).trans link
    · contradiction
  refine {
    sourcePC := by simpa using sourcePC
    targetPC := by simpa [initial_facts.2.2.2.2] using targetPC
    live := ?_
    sourceBase := sourceBase
    targetBase := (congrFun registers 6).symm.trans sourceBase
    stack := stack
    vectors := vectors
    reserved := ⟨congrFun registers 18,congrFun registers 29⟩
    memory := memory
    initialized := initialized
    retainedInit := ?_
    suspendedInit := ?_
    reachable := initial_facts.1
    linkReachable := initial_facts.2.2.1
    sourceLinks := origins (Links.sourceValue (code+72) host) source.machine sourceLink
    targetLinks := origins (Links.targetValue code host) target.machine ((congrFun registers 30).symm.trans sourceLink)
    constants := AbstractFlow.empty_holds _ _ initial_facts.2.1 }
  · intro q member
    have identity := of_decide_eq_true (List.all_eq_true.mp live_identity q member)
    rw [identity,sameView]
  · intro slot fixed byte bound before
    have later := frameInit (8*slot.val+byte) (by have := slot.isLt; omega)
      (by simpa only [BitVec.ofNat_add,BitVec.add_assoc] using before)
    simpa only [BitVec.ofNat_add,BitVec.add_assoc] using later
  · intro parent call suspended
    exact False.elim (Stack.root 0 FrameKeys.root.2 parent call suspended)

#print axioms related
end SPromote.InitialBoundary
