import SDscan.Split.InlineIdent.Origins.Initial

/-! [inferred] The original shaped caller seeds the same origin environment.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — interpret the admitted predecessor registers directly.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_initial_shaped (old : SShape.Run) :
    originInitial.Holds old.a (old.target.machine.x 30) old.target := by
  have entry := old.machine
  refine ⟨by decide +kernel,?_,?_,?_,?_,?_⟩
  · intro r
    rw [origin_initial_lookup]
    rcases r with ⟨r,bound⟩
    by_cases r0 : r = 0
    · subst r
      change OriginFact.Holds _ _ (originAtom .source) (old.target.machine.x 0)
      rw [show old.target.machine.x 0 = old.a.source from entry.2.2.1]
      exact origin_atom_holds old.a _ .source
    by_cases r1 : r = 1
    · subst r
      change OriginFact.Holds _ _ (originAtom .size) (old.target.machine.x 1)
      rw [show old.target.machine.x 1 = BitVec.ofNat 64 old.a.n from entry.2.2.2.1]
      exact origin_atom_holds old.a _ .size
    by_cases r2 : r = 2
    · subst r
      change OriginFact.Holds _ _ (originAtom .tokens) (old.target.machine.x 2)
      rw [show old.target.machine.x 2 = old.a.tokens from entry.2.2.2.2.1]
      exact origin_atom_holds old.a _ .tokens
    by_cases r3 : r = 3
    · subst r
      change OriginFact.Holds _ _ (originAtom .capacity) (old.target.machine.x 3)
      rw [show old.target.machine.x 3 = BitVec.ofNat 64 old.a.tokenCapacity from entry.2.2.2.2.2.1]
      exact origin_atom_holds old.a _ .capacity
    by_cases r4 : r = 4
    · subst r
      change OriginFact.Holds _ _ (originAtom .refusals) (old.target.machine.x 4)
      rw [show old.target.machine.x 4 = old.a.refusals from entry.2.2.2.2.2.2.1]
      exact origin_atom_holds old.a _ .refusals
    by_cases r5 : r = 5
    · subst r
      change OriginFact.Holds _ _ (originAtom .scratch) (old.target.machine.x 5)
      rw [show old.target.machine.x 5 = old.a.scratch from entry.2.2.2.2.2.2.2.1]
      exact origin_atom_holds old.a _ .scratch
    by_cases r6 : r = 6
    · subst r
      change OriginFact.Holds _ _ (originAtom .frames) (old.target.machine.x 6)
      rw [show old.target.machine.x 6 = old.a.frames from entry.2.2.2.2.2.2.2.2]
      exact origin_atom_holds old.a _ .frames
    by_cases r30 : r = 30
    · subst r
      exact origin_atom_holds old.a _ .host
    · have fact : originInitialFact r = originUnknown := by simp [originInitialFact,r0,r1,r2,r3,r4,r5,r6,r30,originUnknown]
      rw [fact]
      exact origin_unknown_holds old.a _ _
  · intro offset fact member
    contradiction
  · intro comparison found
    contradiction
  · intro r cond found
    contradiction
  · intro group member
    contradiction

#print axioms origin_initial_shaped
end SDscan.Split.InlineIdent
