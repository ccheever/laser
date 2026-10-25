import Validator.Showcase.StepProof
import Validator.Showcase.Variant.StepProof
import Validator.Showcase.Utf8Proof
import Validator.Showcase.FragmentV1Lemmas
import Validator.Showcase.FragmentV1Tests

/-!
[observed] `IdentStep.correct` is the fragment-to-byte-spec theorem.
[inferred] Arm64 word refinement is a separate lane's obligation; this import
makes no claim about machine words or hardware conformance.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — the source half of S1.
-/
