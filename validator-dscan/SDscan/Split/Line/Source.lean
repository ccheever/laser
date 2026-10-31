import SDscan.Split.Line.SourcePrefix

/-! [inferred] Package one real predecessor path and its prefix facts.
The package does not assume a descriptor, cursor or length invariant at 76.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — distinguish recovered path evidence from the remaining caller obligations.
-/
namespace SDscan.Split.Line
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

structure SourceTrace (run : Run 3) where
  code : List Arm64.Instr
  decoded : Word.Decodes code (Reference.state 3 run.a run.target)
  safe : Word.Safe code (Reference.state 3 run.a run.target)
  inCode : Word.InCode (before 3).toArtifact code (Reference.state 3 run.a run.target)
  returned : (Word.execute code (Reference.state 3 run.a run.target)).machine.pc =
    (Reference.state 3 run.a run.target).entry.machine.x 30
  observed : (before 3).machine.observation run.a (Word.execute code (Reference.state 3 run.a run.target)) = some run.observation
  abi : ABIFrame (Reference.state 3 run.a run.target).entry.machine
    (Word.execute code (Reference.state 3 run.a run.target)).machine

theorem source_trace (run : Run 3) : Nonempty (SourceTrace run) := by
  obtain ⟨code,decoded,safe,inCode,returned,observed,abi⟩ := SourceWitness.path 3 run
  exact ⟨⟨code,decoded,safe,inCode,returned,observed,abi⟩⟩

theorem source_area (run : Run 3) : SourceArea run.a (Reference.state 3 run.a run.target) := by
  refine ⟨rfl,Contract.source_noWrap run.a run.memory run.contract,?_⟩
  exact Contract.source_initialized (before 3) run.a (Reference.state 3 run.a run.target).machine.mem
    (Reference.state 3 run.a run.target)
    (Reference.admitted 3 run.a run.memory run.target run.contract run.machine run.entry)
    (Reference.machine 3 run.a run.memory run.target run.machine)

structure PrefixFacts (run : Run 3) (state : FragmentV1Machine.State) : Prop where
  entry : state.entry = (Reference.state 3 run.a run.target).entry
  runtime : SClean.ExecutablePath.Runtime lexerS3 (before 3) state
  base : state.machine.x 6 = run.a.frames
  source : SourceArea run.a state
  padding : ∀ i, i < 64 → state.machine.mem (run.a.source+BitVec.ofNat 64 (run.a.n+i)) = 10

theorem prefix_facts (run : Run 3) (trace : SourceTrace run) (headCode rest : List Arm64.Instr)
    (split : trace.code = headCode++rest) :
    PrefixFacts run (Word.execute headCode (Reference.state 3 run.a run.target)) := by
  have decoded := trace.decoded
  have safe := trace.safe
  have inCode := trace.inCode
  rw [split,Word.decodes_append] at decoded
  rw [split,Word.safe_append] at safe
  rw [split,Word.inCode_append] at inCode
  exact ⟨Word.execute_entry _ _,runtime_execute headCode _ (source_initial_runtime run) safe.1,
    source_prefix_base run headCode decoded.1 safe.1 inCode.1,
    (source_area run).execute run.a _ headCode,source_prefix_padding run headCode safe.1⟩

#print axioms source_trace
#print axioms prefix_facts
end SDscan.Split.Line
