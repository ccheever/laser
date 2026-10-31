import SDscan.Split.Line.LinkStep

-- @ref LLP 0002.003#34-producers — recover every actual return origin from source saved-slot store footprints.
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def SourceLinkScope (run : Run 3) (trace : SourceTrace run) : Prop :=
  ∀ instruction rest source, History run trace (instruction::rest) source →
    isLinkSpill instruction = false → LinkOutside run instruction source.machine

theorem links_tail (run : Run 3) (trace : SourceTrace run) (scope : SourceLinkScope run trace)
    (remaining : List Instr) (source : FragmentV1Machine.State) (history : History run trace remaining source)
    (held : Links run source) :
    ∀ headCode rest, remaining = headCode++rest → Links run (Word.execute headCode source) := by
  induction remaining generalizing source with
  | nil =>
    intro headCode rest split
    cases headCode with
    | nil => exact held
    | cons first later => simp at split
  | cons instruction remaining ih =>
    intro headCode rest split
    cases headCode with
    | nil => exact held
    | cons actual later =>
      have equal := List.cons.inj split
      have same := equal.1
      subst actual
      have after := links_step run trace instruction remaining source history held (scope instruction remaining source history)
      exact ih (Word.exec instruction source) history.next after later rest equal.2

theorem source_links (run : Run 3) (trace : SourceTrace run) (scope : SourceLinkScope run trace)
    (headCode rest : List Instr) (split : trace.code = headCode++rest) :
    Links run (Word.execute headCode (Reference.state 3 run.a run.target)) :=
  links_tail run trace scope trace.code _ (initial_history run trace) (initial_links run) headCode rest split

theorem source_returns (run : Run 3) (trace : SourceTrace run) (scope : SourceLinkScope run trace)
    (instruction : Instr) (rest : List Instr) (source : FragmentV1Machine.State)
    (history : History run trace (instruction::rest) source) : ReturnsAt run instruction source.machine := by
  intro rn returned actual
  have current := history.position
  have register := source_return_register _ current.1 instruction current.2.1
  rw [actual] at register
  have same : rn = 30 := of_decide_eq_true register
  subst rn
  have held := source_links run trace scope history.headCode (instruction::rest) history.split
  rw [←history.atState] at held
  simpa +decide [Arm64.State.readX] using held.register

#print axioms source_returns
end SDscan.Split.Line
