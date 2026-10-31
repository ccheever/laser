import SDscan.Split.Quote.OrdinaryPair
import SDscan.Split.Quote.UnchangedFetch

/-! [inferred] A contextual boundary retains actual target placement, byte
and ghost agreement, physical PCs and the checked live-register mask.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — replay unchanged fetched prefixes around the quote substitution.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure ContextBoundary (run : Run 2) (i : Nat) (s t : FragmentV1Machine.State) : Prop where
  bound : i < 4359
  sourcePC : s.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)
  sourceEntry : s.entry = (sourceInitial run).entry
  targetEntry : t.entry = run.target.entry
  runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) t
  registers : RegisterAgree (Dead.live i) s.machine t.machine
  memory : CommonMemory run.a s.machine.mem t.machine.mem
  ghosts : s.initialized = t.initialized

theorem initial_context (run : Run 2) : ContextBoundary run 0 (sourceInitial run) run.target := by
  have pc : (sourceInitial run).machine.pc = run.a.imageBase := by
    change run.target.machine.pc = run.a.imageBase
    simpa only [show (after 2).toArtifact.entryOffset = 0 from rfl,BitVec.add_zero] using run.entry.pc
  refine ⟨by decide,by simpa using pc,rfl,rfl,?_,?_,initial_common run,initial_ghosts run⟩
  · exact SClean.ExecutablePath.Runtime.entry lexerS3 (after 2) run.a run.target
      (SPromote.ContractMemory.machine run.a run.memory run.target run.contract run.machine) run.entry
  · exact ⟨rfl,rfl,rfl,fun _ _ => rfl,fun _ _ => rfl⟩

theorem context_step (run : Run 2) (i j : Nat) (s t : FragmentV1Machine.State)
    (boundary : ContextBoundary run i s t) (different : i ≠ 3669) (next : j ∈ Dead.next i)
    (pc : (Word.exec (Dead.code i) s).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*j))
    (safe : Word.Safe [Dead.code i] s)
    (scope : ∀ event ∈ Lower.accesses (Dead.code i) s.machine, event.load = true →
      ∀ byte, byte < event.bytes → commonByte run.a (event.addr+BitVec.ofNat 64 byte)) :
    Word.Decodes [Dead.code i] t ∧ Word.Safe [Dead.code i] t ∧
      Word.InCode (after 2).toArtifact [Dead.code i] t ∧
      ContextBoundary run j (Word.exec (Dead.code i) s) (Word.exec (Dead.code i) t) := by
  have regions : s.entry.regions = t.entry.regions := by
    rw [boundary.sourceEntry,boundary.targetEntry,run.entry.canonical]
    rfl
  have paired := ordinary_pair run.a i j boundary.bound next s t boundary.registers boundary.memory boundary.ghosts regions safe scope
  have targetInput : t.entry.input = run.a := by rw [boundary.targetEntry,run.entry.canonical]; rfl
  have targetPC : t.machine.pc = t.entry.input.imageBase+BitVec.ofNat 64 (4*i) := by
    rw [targetInput,←boundary.registers.pc,boundary.sourcePC]
  have fetched := unchanged_fetched i boundary.bound different t boundary.runtime targetPC
  have checked := dead_point_checked i boundary.bound
  simp only [Dead.check,Bool.and_eq_true,decide_eq_true_eq] at checked
  have nextBound := (of_decide_eq_true (List.all_eq_true.mp checked.2 j next)).1
  exact ⟨fetched.1,paired.safe,fetched.2,⟨nextBound,pc,boundary.sourceEntry,boundary.targetEntry,
    boundary.runtime.after _ paired.safe.1,paired.registers,paired.memory,paired.ghosts⟩⟩

#print axioms context_step
end SDscan.Split.Quote
