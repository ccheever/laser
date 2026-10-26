import S4Shape.V2.RootMemory.Entry

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — reject an entry relation that admits unrelated executable tasks.
namespace S4Shape.V2.RootMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxHeartbeats 400000
set_option maxRecDepth 16384

def zeroEntry (d : Config) : Config :=
  { d with todo := [.stmt (.ret [.lit (u64 0), .lit (u64 0), .lit (u64 0)])] }

def zeroResult (d : Config) : Result :=
  ⟨.returned [u64 0, u64 0, u64 0], { d with todo := [] }⟩

theorem zero_step (ready : FrameReady shapeRoot d) :
    step shapeProgram (zeroEntry d) = .halt (zeroResult d).outcome (zeroResult d).config := by
  have results := ready.2.1.trans shape_root_results
  have callers := root_callers_nil ready
  have returned : returnValues { d with todo := [] } [u64 0, u64 0, u64 0] =
      .ok (.halt (zeroResult d).outcome (zeroResult d).config) := by
    unfold returnValues
    simp only [results, callers]
    simp [Ty.accepts, u64, zeroResult, BEq.beq, instBEqWidth.beq,
      Pure.pure, Except.pure, callers]
  exact step_return shapeProgram { d with todo := [] } _ _ _ rfl returned

theorem zero_run (ready : FrameReady shapeRoot d) :
    run shapeProgram 1 (zeroEntry d) = zeroResult d := by
  simp only [run, zero_step ready]

theorem zero_safe (a : EntryInput) (ready : FrameReady shapeRoot d) :
    AccessSafe shapeProgram a 1 (zeroEntry d) := by
  simp only [AccessSafe, zero_step ready]
  exact Or.inl rfl

theorem zero_observed (a : EntryInput) (d : Config) :
    observeResult a (zeroResult d) = some (observe a d.state.mem 0 0 0) := by
  simp [zeroResult, observeResult, observeChecked, observedInitialized, u64]


#print axioms zero_step
#print axioms zero_run
end S4Shape.V2.RootMemory
