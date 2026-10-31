import SDscan.Split.Line.Source

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain exact predecessor-prefix evidence while replaying its remaining instructions.
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

structure History (run : Run 3) (trace : SourceTrace run) (remaining : List Instr)
    (state : FragmentV1Machine.State) where
  headCode : List Instr
  split : trace.code = headCode++remaining
  atState : state = Word.execute headCode (Reference.state 3 run.a run.target)

def initial_history (run : Run 3) (trace : SourceTrace run) :
    History run trace trace.code (Reference.state 3 run.a run.target) := ⟨[],rfl,rfl⟩

def History.after {run trace remaining state} (history : History run trace remaining state)
    (segment rest : List Instr) (split : remaining = segment++rest) :
    History run trace rest (Word.execute segment state) := {
  headCode := history.headCode++segment
  split := history.split.trans ((congrArg (fun code => history.headCode++code) split).trans (List.append_assoc ..).symm)
  atState := by rw [Word.execute_append,←history.atState] }

def History.next {run trace instruction rest state} (history : History run trace (instruction::rest) state) :
    History run trace rest (Word.exec instruction state) := by
  exact history.after [instruction] rest rfl

theorem History.decoded {run trace remaining state} (history : History run trace remaining state) :
    Word.Decodes remaining state := by
  have decoded := trace.decoded
  rw [history.split,Word.decodes_append] at decoded
  rw [history.atState]
  exact decoded.2

theorem History.safe {run trace remaining state} (history : History run trace remaining state) :
    Word.Safe remaining state := by
  have safe := trace.safe
  rw [history.split,Word.safe_append] at safe
  rw [history.atState]
  exact safe.2

theorem History.inCode {run trace remaining state} (history : History run trace remaining state) :
    Word.InCode (before 3).toArtifact remaining state := by
  have valid := trace.inCode
  rw [history.split,Word.inCode_append] at valid
  rw [history.atState]
  exact valid.2

theorem History.facts {run trace remaining state} (history : History run trace remaining state) : PrefixFacts run state := by
  rw [history.atState]
  exact prefix_facts run trace history.headCode remaining history.split

theorem History.returned {run trace remaining state} (history : History run trace remaining state) :
    (Word.execute remaining state).machine.pc = run.target.entry.machine.x 30 := by
  rw [history.atState,←Word.execute_append,←history.split]
  have host : (Reference.state 3 run.a run.target).entry.machine.x 30 = run.target.entry.machine.x 30 := by
    rw [run.entry.canonical]
    rfl
  exact trace.returned.trans host

#print axioms History.facts
end SDscan.Split.Line
