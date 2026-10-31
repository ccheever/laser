import SDscan.Split.InlineIdent.Origins.Facts
import SDscan.Split.InlineIdent.Original

/-! [inferred] The abstract entry environment describes the actual admitted caller.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — seed origin interpretation from MachineEntry.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def originInitialFact (r : Nat) : OriginFact := match r with
  | 0 => originAtom .source | 1 => originAtom .size | 2 => originAtom .tokens
  | 3 => originAtom .capacity | 4 => originAtom .refusals | 5 => originAtom .scratch
  | 6 => originAtom .frames | 30 => originAtom .host | _ => {}

theorem origin_initial_lookup : ∀ r : Fin 31,
    originInitial.gp[r.val]?.getD {} = originInitialFact r.val := by decide +kernel

theorem origin_initial_holds (run : Run 1) :
    originInitial.Holds run.a ((originalInitial run).machine.x 30) (originalInitial run) := by
  have entry := original_machine run
  refine ⟨by decide +kernel,?_,?_,?_,?_,?_⟩
  · intro r
    rw [origin_initial_lookup]
    rcases r with ⟨r,bound⟩
    by_cases r0 : r = 0
    · subst r
      change OriginFact.Holds _ _ (originAtom .source) ((originalInitial run).machine.x 0)
      rw [show (originalInitial run).machine.x 0 = run.a.source from entry.2.2.1]
      exact origin_atom_holds run.a _ .source
    by_cases r1 : r = 1
    · subst r
      change OriginFact.Holds _ _ (originAtom .size) ((originalInitial run).machine.x 1)
      rw [show (originalInitial run).machine.x 1 = BitVec.ofNat 64 run.a.n from entry.2.2.2.1]
      exact origin_atom_holds run.a _ .size
    by_cases r2 : r = 2
    · subst r
      change OriginFact.Holds _ _ (originAtom .tokens) ((originalInitial run).machine.x 2)
      rw [show (originalInitial run).machine.x 2 = run.a.tokens from entry.2.2.2.2.1]
      exact origin_atom_holds run.a _ .tokens
    by_cases r3 : r = 3
    · subst r
      change OriginFact.Holds _ _ (originAtom .capacity) ((originalInitial run).machine.x 3)
      rw [show (originalInitial run).machine.x 3 = BitVec.ofNat 64 run.a.tokenCapacity from entry.2.2.2.2.2.1]
      exact origin_atom_holds run.a _ .capacity
    by_cases r4 : r = 4
    · subst r
      change OriginFact.Holds _ _ (originAtom .refusals) ((originalInitial run).machine.x 4)
      rw [show (originalInitial run).machine.x 4 = run.a.refusals from entry.2.2.2.2.2.2.1]
      exact origin_atom_holds run.a _ .refusals
    by_cases r5 : r = 5
    · subst r
      change OriginFact.Holds _ _ (originAtom .scratch) ((originalInitial run).machine.x 5)
      rw [show (originalInitial run).machine.x 5 = run.a.scratch from entry.2.2.2.2.2.2.2.1]
      exact origin_atom_holds run.a _ .scratch
    by_cases r6 : r = 6
    · subst r
      change OriginFact.Holds _ _ (originAtom .frames) ((originalInitial run).machine.x 6)
      rw [show (originalInitial run).machine.x 6 = run.a.frames from entry.2.2.2.2.2.2.2.2]
      exact origin_atom_holds run.a _ .frames
    by_cases r30 : r = 30
    · subst r
      exact origin_atom_holds run.a _ .host
    · have fact : originInitialFact r = originUnknown := by simp [originInitialFact,r0,r1,r2,r3,r4,r5,r6,r30,originUnknown]
      rw [fact]
      exact origin_unknown_holds run.a _ _
  · intro offset fact member
    contradiction
  · intro comparison found
    contradiction
  · intro r cond found
    contradiction
  · intro group member
    contradiction

#print axioms origin_initial_holds
end SDscan.Split.InlineIdent
