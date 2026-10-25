import Validator.Lower.FragmentV1.Safety

/-!
[inferred] The completion assembly has no IR execution premise. A future
construct simulation supplies its path, observation and host-restore facts.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — all completion conjuncts refer to one actual encoded run.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
open FragmentV1Machine
namespace Word

theorem externalReturn (image : Artifact) (is : List Arm64.Instr)
    (s : FragmentV1Machine.State) (hd : Decodes is s) (hc : InCode image is s)
    (he : (execute is s).machine.pc = s.entry.machine.x 30)
    (ha : (s.entry.machine.x 30).toNat % 4 = 0)
    (ho : ¬ InsideImage image.words s.entry.input.imageBase (s.entry.machine.x 30)) :
    ExternalReturnOnlyAtCompletion image.words is.length s := by
  intro k hk t ht
  constructor
  · intro hlt
    exact (fetchedPCsValid image is s hd hc k hlt t ht).2.1
  · intro heq
    subst k
    have hr := congrArg (Option.map FragmentV1Machine.State.machine) (run_of_decodes is s hd)
    rw [FragmentV1Machine.run_projection] at hr
    have ht' : t = (execute is s).machine := Option.some.inj (ht.symm.trans hr)
    rw [ht', he]
    exact ⟨rfl, ha, ho⟩

theorem reserved_execute (is : List Arm64.Instr) (s : FragmentV1Machine.State)
    (hr : ∀ i ∈ is, ReservedInstruction i) :
    let t := (execute is s).machine
    t.sp = s.machine.sp ∧ t.x 6 = s.machine.x 6 ∧ t.x 18 = s.machine.x 18 ∧
      t.x 29 = s.machine.x 29 ∧
      (∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → t.v r = s.machine.v r) := by
  induction is generalizing s with
  | nil => exact ⟨rfl, rfl, rfl, rfl, by intros; rfl⟩
  | cons i is ih =>
    have hfirst := hr i (by simp) s.machine
    have hrest := ih (exec i s) (fun j hj => hr j (by simp [hj]))
    exact ⟨hrest.1.trans hfirst.1, hrest.2.1.trans hfirst.2.1,
      hrest.2.2.1.trans hfirst.2.2.1, hrest.2.2.2.1.trans hfirst.2.2.2.1,
      fun r hl hu => (hrest.2.2.2.2 r hl hu).trans (hfirst.2.2.2.2 r hl hu)⟩

/-- The body-state side condition is necessary under the frozen completion
signature; InterfaceObstructions proves why it cannot be omitted. -/
theorem completion_of_path (image : Image) (a : EntryInput) (s : FragmentV1Machine.State)
    (is : List Arm64.Instr) (o : Observation)
    (hd : Decodes is s) (hs : Safe is s) (hc : InCode image.toArtifact is s)
    (hr : ∀ i ∈ is, ReservedInstruction i) (hregions : CompatibleRegions s)
    (ha : s.entry.input = a)
    (he : (execute is s).machine.pc = s.entry.machine.x 30)
    (halign : (s.entry.machine.x 30).toNat % 4 = 0)
    (hout : ¬ InsideImage image.words s.entry.input.imageBase (s.entry.machine.x 30))
    (hobs : image.machine.observation a (execute is s) = some o)
    (habi : ABIFrame s.entry.machine (execute is s).machine)
    (hlink : s.machine.x 30 = s.entry.machine.x 30) :
    MachineCompletion image a s o := by
  refine ⟨is.length, execute is s, run_of_decodes is s hd, ?_, hobs,
    dataSafe is s ha hd hs, fetchedPCsValid image.toArtifact is s hd hc,
    externalReturn image.toArtifact is s hd hc he halign hout, spConstant is s hd hr,
    habi.2.1.trans hlink.symm, execute_immutable is s hregions hs, habi⟩
  exact he.trans (congrArg (fun entry => entry.machine.x 30) (execute_entry is s)).symm

/-- A projection needs no assumption about ghosts once an encoded path exists. -/
theorem raw_run (is : List Arm64.Instr) (s : FragmentV1Machine.State) (hd : Decodes is s) :
    Arm64.run is.length s.machine = some (execute is s).machine := by
  rw [← FragmentV1Machine.run_projection, run_of_decodes is s hd]
  rfl

#print axioms externalReturn
#print axioms reserved_execute
#print axioms completion_of_path
#print axioms raw_run
end Word
end Validator.Lower.FragmentV1
