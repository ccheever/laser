import S4Homes.R3.Contracts
/-!
[observed] A small accepted program witnesses that S4 Static cannot supply
S3's loop-preparation restriction. This is a counterexample to that proposed
static implication, not a formal refutation of the entire simulation row.
-- @ref LLP 0002.003#118-s4-the-route — expose the remaining configured control boundary honestly.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.Control.PreparationObstruction
open Showcase.FragmentV1 FragmentV1Alloc

def site : Site := ⟨"preparation", 0, 0, []⟩
def zero : Expr := .lit (.bits .w64 0)
def ann : LoopAnn := ⟨"loop", [⟨.lit (.bool true), site⟩], zero, site, [], [], []⟩
def badBody : Stmt := .seq
  (.while .skip (.lit (.bool true)) ann
    (.while .breakLoop (.lit (.bool false)) ann .skip))
  (.ret [zero, zero, zero])
def root : Function := {
  name := "main", declarationId := "main"
  locals := [⟨"n", .int .w64 .unsigned .size, "n"⟩, ⟨"cap", .int .w64 .unsigned .size, "cap"⟩]
  params := [.buffer ⟨"source", "u8", false⟩, .value "n", .buffer ⟨"tokens", "Token", true⟩,
    .value "cap", .buffer ⟨"refusals", "Refusal", true⟩, .buffer ⟨"levels", "Level", true⟩,
    .buffer ⟨"saved", "Level", true⟩]
  results := List.replicate 3 (.int .w64 .unsigned .size)
  body := badBody }
def base : Program := {
  provenance := ⟨"fragment-v1", "preparation", "", "", [], []⟩
  layouts := [sourceLayout, tokenLayout, refusalLayout, levelLayout]
  constants := []
  functions := [root]
  entry := {
    function := "main", source := "source", logicalLength := "n", tokens := "tokens"
    tokenCapacity := "cap", refusals := "refusals", levels := "levels", saved := "saved"
    frameArea := "frames", frameBytes := 0 } }

def program : Program := {base with entry := {base.entry with frameBytes := frameBytes (plan base)}}
theorem validates : program.validate = .ok () := by rfl

theorem unsupported : Certificate.loopPreparationsSupported root.body = false := by decide

theorem compiles : ∃ image,
    (compiler nozeroWide).compile_with program (plan program) = .ok image := by
  have success : (match (compiler nozeroWide).compile_with program (plan program) with
    | .ok _ => true | .error _ => false) = true := by decide +kernel
  cases run : (compiler nozeroWide).compile_with program (plan program) with
  | error message => simp only [run, Bool.false_eq_true] at success
  | ok image => exact ⟨image, rfl⟩

#print axioms compiles
theorem static_without_support : ∃ image,
    R3.Static program (plan program) image ∧
      program.function root.name = .ok root ∧
      Certificate.loopPreparationsSupported root.body = false := by
  obtain ⟨image, compiled⟩ := compiles
  exact ⟨image, static_of_compile _ _ _ compiled, rfl, unsupported⟩

/-- Source exits skip loopTest; the inner loop has no active body marker yet. -/
theorem source_break_skips_preparation (p : Program) (ir : Config)
    (prep body : Stmt) (condition : Expr) (inner outer : LoopAnn)
    (outerPrep outerBody : Stmt) (outerCondition : Expr) (rank : List Nat)
    (rest : List Task) :
    step p {ir with todo := (.stmt .breakLoop ::
      .loopTest prep condition inner body none ::
      .loopNext outerPrep outerCondition outer outerBody rank :: rest)} =
      .next {ir with todo := .loopBreak outer :: rest} := by
  rfl

#print axioms static_without_support
#print axioms source_break_skips_preparation
end Validator.Lower.FragmentV1.S4Homes.R3.Control.PreparationObstruction
