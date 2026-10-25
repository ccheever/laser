import ZContract

/-!
[inferred] (orchestrator) S3 changes only the unused private-frame extent.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — frozen IR, explicit private frames.
-/
namespace Validator.Showcase.FragmentV1

/-- The sole adaptation of the frozen constructor tree. -/
def withFrameBytes (p : Program) (bytes : Nat) : Program :=
  { p with entry := { p.entry with frameBytes := bytes } }

def lexerS3 : Program := withFrameBytes LaserFragment.program 25904

@[simp] theorem checkStmt_withFrameBytes (p : Program) (bytes : Nat)
    (f : Frame) (depth : Nat) (stmt : Stmt) :
    checkStmt (withFrameBytes p bytes) f depth stmt = checkStmt p f depth stmt := by
  induction stmt generalizing depth <;> simp only [checkStmt, *] <;> rfl

@[simp] theorem checkDAG_withFrameBytes (p : Program) (bytes fuel : Nat)
    (path : List Name) (name : Name) :
    checkDAG (withFrameBytes p bytes) fuel path name = checkDAG p fuel path name := by
  induction fuel generalizing path name with
  | zero => rfl
  | succ fuel ih => simp only [checkDAG, ih]; rfl

@[simp] theorem validate_withFrameBytes (p : Program) (bytes : Nat) :
    (withFrameBytes p bytes).validate = p.validate := by
  simp only [Program.validate, checkStmt_withFrameBytes, checkDAG_withFrameBytes]
  rfl

@[simp] theorem step_withFrameBytes (p : Program) (bytes : Nat) (c : Config) :
    step (withFrameBytes p bytes) c = step p c := by rfl

@[simp] theorem run_withFrameBytes (p : Program) (bytes fuel : Nat) (c : Config) :
    run (withFrameBytes p bytes) fuel c = run p fuel c := by
  induction fuel generalizing c with
  | zero => rfl
  | succ fuel ih => simp only [run, step_withFrameBytes]; split <;> simp_all

theorem programContract_withFrameBytes (p : Program) (bytes : Nat)
    (h : ProgramContract p) : ProgramContract (withFrameBytes p bytes) := by
  exact ⟨(validate_withFrameBytes p bytes).trans h.1, h.2⟩

theorem lexerS3_programContract : ProgramContract lexerS3 :=
  programContract_withFrameBytes _ _ LaserFragment.program_contract

@[simp] theorem lexerS3_validate : lexerS3.validate = LaserFragment.program.validate :=
  validate_withFrameBytes _ _
@[simp] theorem lexerS3_step (c : Config) : step lexerS3 c = step LaserFragment.program c :=
  step_withFrameBytes _ _ _
@[simp] theorem lexerS3_run (fuel : Nat) (c : Config) :
    run lexerS3 fuel c = run LaserFragment.program fuel c := run_withFrameBytes _ _ _ _

theorem lexerS3_frozen_fields :
    lexerS3.functions = LaserFragment.program.functions ∧
    lexerS3.layouts = LaserFragment.program.layouts ∧
    lexerS3.constants = LaserFragment.program.constants ∧
    lexerS3.provenance = LaserFragment.program.provenance ∧
    lexerS3.entry = { LaserFragment.program.entry with frameBytes := 25904 } :=
  ⟨rfl, rfl, rfl, rfl, rfl⟩

#print axioms lexerS3_programContract
#print axioms lexerS3_run
end Validator.Showcase.FragmentV1
