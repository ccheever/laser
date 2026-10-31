import SDscan.Split.Line.SourceHead
import SDscan.Split.Line.ReservedChecks
import SDscan.Split.Line.Safety

/-! [inferred] Prefix facts follow from the actual predecessor execution.
They require no previous dscan row or target trace assumption.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — recover canonical source bytes and frame base from a real fetched path.
-/
namespace SDscan.Split.Line
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem source_path_reserved (code : List Arm64.Instr) (state : FragmentV1Machine.State)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (before 3) state)
    (decoded : Word.Decodes code state) (safe : Word.Safe code state)
    (inCode : Word.InCode (before 3).toArtifact code state) :
    ∀ instruction ∈ code, ReservedInstruction instruction := by
  induction code generalizing state with
  | nil => intro instruction member; cases member
  | cons instruction rest ih =>
    obtain ⟨index,bound,pin,_pc⟩ := source_head state instruction runtime inCode.1 decoded.1
    intro i member
    rcases List.mem_cons.mp member with rfl | tail
    · exact source_reserved index bound i pin
    · exact ih (Word.exec instruction state) (runtime.after instruction safe.1) decoded.2 safe.2 inCode.2 i tail

theorem runtime_execute (code : List Arm64.Instr) (state : FragmentV1Machine.State)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (before 3) state) (safe : Word.Safe code state) :
    SClean.ExecutablePath.Runtime lexerS3 (before 3) (Word.execute code state) := by
  induction code generalizing state with
  | nil => exact runtime
  | cons instruction rest ih => exact ih _ (runtime.after instruction safe.1) safe.2

theorem execute_base (code : List Arm64.Instr) (state : FragmentV1Machine.State)
    (reserved : ∀ instruction ∈ code, ReservedInstruction instruction) :
    (Word.execute code state).machine.x 6 = state.machine.x 6 := by
  induction code generalizing state with
  | nil => rfl
  | cons instruction rest ih =>
    exact (ih _ (fun i member => reserved i (by simp [member]))).trans
      (reserved instruction (by simp) state.machine).2.1

theorem source_initial_runtime (run : Run 3) :
    SClean.ExecutablePath.Runtime lexerS3 (before 3) (Reference.state 3 run.a run.target) :=
  SClean.ExecutablePath.Runtime.entry lexerS3 (before 3) run.a (Reference.state 3 run.a run.target)
    (Reference.admitted 3 run.a run.memory run.target run.contract run.machine run.entry)
    (Reference.artifact 3 run.a run.target run.entry)

theorem source_prefix_base (run : Run 3) (headCode : List Arm64.Instr)
    (decoded : Word.Decodes headCode (Reference.state 3 run.a run.target))
    (safe : Word.Safe headCode (Reference.state 3 run.a run.target))
    (inCode : Word.InCode (before 3).toArtifact headCode (Reference.state 3 run.a run.target)) :
    (Word.execute headCode (Reference.state 3 run.a run.target)).machine.x 6 = run.a.frames := by
  rw [execute_base headCode _ (source_path_reserved headCode _ (source_initial_runtime run) decoded safe inCode)]
  exact run.machine.2.2.2.2.2.2.2.2

theorem source_prefix_padding (run : Run 3) (headCode : List Arm64.Instr)
    (safe : Word.Safe headCode (Reference.state 3 run.a run.target))
    (i : Nat) (bound : i < 64) :
    (Word.execute headCode (Reference.state 3 run.a run.target)).machine.mem
      (run.a.source+BitVec.ofNat 64 (run.a.n+i)) = 10 := by
  let initial := Reference.state 3 run.a run.target
  have contract := Reference.admitted 3 run.a run.memory run.target run.contract run.machine run.entry
  have unchanged := Word.execute_immutable headCode initial (source_initial_runtime run).compatible safe
  let region := Contract.sourceRegion run.a
  have member : region ∈ initial.entry.regions := Contract.source_member run.a
  have contains := Hoare.CoreRules.region_offset_contains region (Contract.source_noWrap run.a initial.machine.mem contract)
    (run.a.n+i) (by change run.a.n+i < run.a.n+64; omega)
  have preserved := unchanged region member rfl _ contains
  change (Word.execute headCode initial).machine.mem (run.a.source+BitVec.ofNat 64 (run.a.n+i)) =
    initial.machine.mem (run.a.source+BitVec.ofNat 64 (run.a.n+i)) at preserved
  rw [preserved]
  exact contract.2.2.2.2.2.1 i bound

#print axioms source_prefix_base
#print axioms source_prefix_padding
end SDscan.Split.Line
