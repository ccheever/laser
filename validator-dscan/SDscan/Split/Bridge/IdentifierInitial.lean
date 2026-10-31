import SDscan.Split.Bridge.IdentifierRelation

/-! [observed] Entry inhabits the frozen identifier invariant using the
existing admission, origin, live and memory lemmas. This closes OSlice.initial's
adapter without assuming a slice or an Inline target completion.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — establish the invariant at the actual admitted entry.
-/
namespace SDscan.Split.Bridge
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem identifier_related_initial (c : IdentifierContext) (slots : List Nat) :
    IdentifierRelated c slots [] c.run.target := by
  have nonempty : c.old.shaped ≠ [] :=
    InlineIdent.shaped_suffix_nonempty c.old [] c.old.shaped rfl 0 (by decide)
      (by
        have pc := c.old.entry.pc
        change c.old.target.machine.pc = c.old.a.imageBase+0 at pc
        exact pc)
  refine ⟨⟨c.old.shaped,rfl⟩,⟨[],rfl,⟨trivial,trivial,trivial⟩⟩,rfl,?_,?_,?_,?_,?_,?_⟩
  · change c.old.target.entry.regions = c.run.target.entry.regions
    rw [c.initial]
    change entryRegions lexerS3 c.run.a = c.run.target.entry.regions
    rw [c.run.entry.canonical]
    rfl
  · change c.old.target.machine.pc = c.run.target.machine.pc
    rw [c.initial]
    rfl
  · change c.old.target.machine.sp = c.run.target.machine.sp
    rw [c.initial]
    rfl
  · intro r _lo _hi
    change c.old.target.machine.v r = c.run.target.machine.v r
    rw [c.initial]
    rfl
  · exact SClean.ExecutablePath.Runtime.entry lexerS3 (before 2) c.run.a c.run.target
      (SPromote.ContractMemory.machine c.run.a c.run.memory c.run.target c.run.contract c.run.machine) c.run.entry
  · apply Or.inr
    refine ⟨Ne.symm nonempty,0,by decide,?_,?_,?_⟩
    · exact InlineIdent.origin_replay_initial c.old
    · change InlineIdent.ReplayLive (InlineIdent.replayRow 0).live c.old.target.machine c.run.target.machine
      rw [c.initial]
      exact InlineIdent.replay_initial_live c.run _
    · change InlineIdent.ReplayMemory c.old.a (InlineIdent.replayRow 0).live c.old.target c.run.target
      rw [c.input,c.initial]
      exact InlineIdent.replay_initial_memory c.run _

#print axioms identifier_related_initial
end SDscan.Split.Bridge
