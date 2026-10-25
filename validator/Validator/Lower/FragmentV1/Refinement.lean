import Validator.Lower.FragmentV1.PrefixCompletion

/-!
[inferred] The repaired body completion composes back into the unchanged public
RefinesAt statement only after starting at the canonical raw lift. No caller
StateRel or initialized home is introduced at the public boundary.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain raw-entry linkRestored in public refinement.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1 FragmentV1Machine

theorem refinesAt_of_raw_completion (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (raw : Arm64.State) (irFuel : Nat) (result : Result) (o : Observation)
    (ha : ArtifactEntryFor p image.toArtifact a (lift p a raw))
    (hir : run p irFuel ir = result) (ho : observeResult a result = some o)
    (hs : AccessSafe p a irFuel ir) (hi : ImmutablePreserved p a ir.state.mem result.config.state.mem)
    (hm : MachineCompletion image a (lift p a raw) o) :
    RefinesAt p image.machine a ir (lift p a raw) := by
  obtain ⟨fuel, final, hrun, hnormal, hobs, hdata, hfetch, hexit, hsp, hlr, himm, _, _⟩ := hm
  exact ⟨ha.extent, ha.placed, irFuel, fuel, result, final, o, hir, ho,
    hrun, hnormal, hobs, hs, hi, hdata, hfetch, hexit, hsp, hlr, himm⟩

/-- Project one raw Arm64 run, ABI and actual checked observation, from the
same completion witness. The ghost entry is determined by raw, p and a. -/
theorem raw_run_of_completion (p : Program) (image : Image) (a : EntryInput)
    (raw : Arm64.State) (o : Observation) (h : MachineCompletion image a (lift p a raw) o) :
    ∃ fuel final, Arm64.run fuel raw = some final ∧ final.pc = raw.x 30 ∧
      final.x 30 = raw.x 30 ∧ ABIFrame raw final ∧
      ∃ initialized, observeChecked a final.mem initialized
        (final.x 0).toNat (final.x 1).toNat (final.x 2).toNat = some o := by
  obtain ⟨fuel, final, hrun, hnormal, hobs, _, _, _, _, hlr, _, habi, _⟩ := h
  have he := Word.run_entry hrun
  have hr : Arm64.run fuel raw = some final.machine := by
    have hp := congrArg (Option.map FragmentV1Machine.State.machine) hrun
    exact (FragmentV1Machine.run_projection fuel (lift p a raw)).symm.trans hp
  refine ⟨fuel, final.machine, hr, ?_, hlr, habi, final.initialized, hobs⟩
  change final.machine.pc = (lift p a raw).entry.machine.x 30
  exact hnormal.trans (congrArg (fun entry => entry.machine.x 30) he)

/-- The strengthened Refines ABI conjunct quantifies over any completed run.
First-external-return monitoring forces its fuel and final state to be the
same witness carried by MachineCompletion. -/
theorem completed_run_abi (p : Program) (image : Image) (a : EntryInput)
    (raw : Arm64.State) (o : Observation)
    (h : MachineCompletion image a (lift p a raw) o)
    (fuel : Nat) (final : FragmentV1Machine.State)
    (hrun : FragmentV1Machine.run fuel (lift p a raw) = some final)
    (hexit : ExternalReturnOnlyAtCompletion image.words fuel (lift p a raw)) :
    ABIFrame raw final.machine ∧ ReservedConstant fuel (lift p a raw) := by
  obtain ⟨n, t, ht, _, _, _, _, he, _, _, _, habi, hreserved⟩ := h
  have raw_t : Arm64.run n raw = some t.machine := by
    have hp := congrArg (Option.map FragmentV1Machine.State.machine) ht
    exact (FragmentV1Machine.run_projection n (lift p a raw)).symm.trans hp
  have raw_final : Arm64.run fuel raw = some final.machine := by
    have hp := congrArg (Option.map FragmentV1Machine.State.machine) hrun
    exact (FragmentV1Machine.run_projection fuel (lift p a raw)).symm.trans hp
  have sameFuel : n = fuel := by
    rcases Nat.lt_trichotomy n fuel with hlt | heq | hlt
    · exact False.elim ((he n (by omega) t.machine raw_t).2 rfl |>.2.2
        ((hexit n (by omega) t.machine raw_t).1 hlt))
    · exact heq
    · exact False.elim ((hexit fuel (by omega) final.machine raw_final).2 rfl |>.2.2
        ((he fuel (by omega) final.machine raw_final).1 hlt))
  subst fuel
  have sameFinal : t = final := Option.some.inj (ht.symm.trans hrun)
  subst final
  exact ⟨habi, hreserved⟩

#print axioms completed_run_abi
#print axioms refinesAt_of_raw_completion
#print axioms raw_run_of_completion
end Validator.Lower.FragmentV1
