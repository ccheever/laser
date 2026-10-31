import SDscan.Split.Line.Empty.Route

/-! [inferred] A closed special case of the frozen completion for n = 0.
The general nonempty LineRow remains separate and open.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — close the actual empty-input target path without postulating any prefix provenance.
-/
namespace SDscan.Split.Line.Empty
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem replay_corridor (run : Run 3) (trace : SourceTrace run) (old : SShape.Run)
    (input : old.a = run.a) (entry : old.target = Baseline.scalar run) (empty : run.a.n = 0)
    (remaining : List Instr) (source target scalar : FragmentV1Machine.State)
    (history : History run trace remaining source) (route : Route run source)
    (related : Strong run source target) (mirror : Mirror run source scalar) (host : Host run source)
    (cursor : ScalarCursor old history.headCode scalar) : Replay run remaining source target := by
  induction remaining generalizing source target scalar with
  | nil => exact ⟨[],trivial,trivial,trivial,(by intro i member; cases member),related.boundary 4423⟩
  | cons instruction rest ih =>
    obtain ⟨scalarRest,scalarSplit⟩ := scalar_current run trace old input entry instruction rest source scalar history route.inside mirror cursor
    have scope := scalar_store_scope run trace old input instruction rest source scalar history route.inside mirror cursor scalarRest scalarSplit
    obtain ⟨decoded,safe,inCode,reserved,after⟩ := step run trace instruction rest source target history route.inside related
    have afterMirror := mirror_step run trace instruction rest source scalar history route.inside mirror
    have afterHost := host_step run trace instruction rest source history route.inside host
      (store_scope_links run instruction source history.facts.base scope)
    have afterCursor := cursor.next instruction scalarRest scalarSplit
    cases rest with
    | nil =>
      exact ⟨[instruction],decoded,safe,inCode,(by intro i member; cases List.mem_singleton.mp member; exact reserved),after.boundary 4423⟩
    | cons following later =>
      have afterRoute := route_step run trace empty instruction following later source history route host
      have tail := ih (Word.exec instruction source) (Word.exec instruction target) (Word.exec instruction scalar)
        history.next afterRoute after afterMirror afterHost afterCursor
      exact replay_append run [instruction] [instruction] (following::later) source target decoded safe inCode
        (by intro i member; cases List.mem_singleton.mp member; exact reserved) tail

theorem completion (run : Run 3) (empty : run.a.n = 0) : MachineCompletion (after 3) run.a run.target run.observation := by
  obtain ⟨trace⟩ := source_trace run
  obtain ⟨old,input,entry⟩ := Baseline.witness run
  apply completion_of_replay run trace
  exact replay_corridor run trace old input entry empty trace.code _ run.target (Baseline.scalar run)
    (initial_history run trace) (initial_route run) (initial_strong run) (initial_mirror run) (initial_host run)
    ⟨old.shaped,rfl,entry.symm⟩

#print axioms completion
end SDscan.Split.Line.Empty
